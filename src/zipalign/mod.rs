use std::io::{Read, Seek, Write};

mod zip;
use anyhow::Context;
use zip::{END_OF_CENTRAL_DIRECTORY_MAGIC, EndOfCentralDirectoryRecord, read_u32};

use crate::zipalign::zip::CentralDirectoryEntry;

pub fn dosomething<T: Read + Seek, W: Write + Seek>(
    mut reader: T,
    mut writer: W,
) -> anyhow::Result<()> {
    // find eocd pos
    let eocd_pos = find_eocd(&mut reader).context("find eocd error")?;
    reader.seek(std::io::SeekFrom::Start(eocd_pos + 4))?;

    // read eocs and check
    let eocd = EndOfCentralDirectoryRecord::parse(&mut reader)?;
    if eocd.number_of_central_dir_entries_total != eocd.number_of_central_dir_entries_on_disk
        || eocd.disk_number != 0
        || eocd.disk_of_central_directory != 0
    {
        anyhow::bail!("split-zip is not supported");
    }

    // read central directory entries
    reader.seek(std::io::SeekFrom::Start(
        eocd.central_directory_offset as u64,
    ))?;

    let mut entries = Vec::new();

    for _ in 0..eocd.number_of_central_dir_entries_total {
        let entry = zip::CentralDirectoryEntry::parse(&mut reader)?;
        let zip_entry = zip::ZipEntry::from_centrai_directory_entry(&mut reader, &entry)?;

        entries.push(zip_entry);
    }

    // check end of central directory
    if read_u32(&mut reader)? != 0x06054b50 {
        anyhow::bail!("invalid eocd magic");
    }

    // write local file headers and data with alignment
    for entry in &mut entries {
        entry.local_file_header_offset = writer.seek(std::io::SeekFrom::Current(0))?;
        entry.local_file_header.write_align(
            &mut writer,
            if entry.local_file_header.is_directory() || entry.local_file_header.is_compressed() {
                0
            } else {
                4
            },
        )?;

        reader.seek(std::io::SeekFrom::Start(entry.data_offset as u64))?;
        let mut buf = vec![0u8; entry.local_file_header.compressed_size as usize];
        reader.read_exact(&mut buf)?;
        writer.write_all(&buf)?;
    }

    // write central directory entries
    let central_directory_offset = writer.seek(std::io::SeekFrom::Current(0))?;
    for entry in &entries {
        CentralDirectoryEntry {
            local_file_header_offset: entry.local_file_header_offset as u32,
            ..entry.central_directory_entry.clone()
        }
        .write(&mut writer)?;
    }
    let end_of_central_directory_offset = writer.seek(std::io::SeekFrom::Current(0))?;

    // write end of central directory
    let new_eocd = EndOfCentralDirectoryRecord {
        central_directory_offset: central_directory_offset as u32,
        central_directory_size: (end_of_central_directory_offset - central_directory_offset) as u32,
        ..eocd.clone()
    };
    new_eocd.write(&mut writer)?;

    Ok(())
}

fn find_eocd<T: Read + Seek>(mut io: T) -> anyhow::Result<u64> {
    let size = io.seek(std::io::SeekFrom::End(0))?;

    let mut start_find_pos = size - 4;
    loop {
        if start_find_pos <= 0 {
            anyhow::bail!("failed to read eocd");
        }

        io.seek(std::io::SeekFrom::Start(start_find_pos))?;

        if read_u32(&mut io)? == END_OF_CENTRAL_DIRECTORY_MAGIC {
            return Ok(start_find_pos);
        }

        start_find_pos -= 1;
    }
}
