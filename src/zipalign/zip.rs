use std::io::{Read, Seek, Write};

pub(crate) const CENTRAL_DIRECTORY_MAGIC: u32 = 0x02014b50;
pub(crate) const LOCAL_FILE_MAGIC: u32 = 0x04034b50;
pub(crate) const END_OF_CENTRAL_DIRECTORY_MAGIC: u32 = 0x06054b50;

#[derive(Debug, Clone)]
pub(crate) struct EndOfCentralDirectoryRecord {
    pub disk_number: u16,
    pub disk_of_central_directory: u16,
    pub number_of_central_dir_entries_on_disk: u16,
    pub number_of_central_dir_entries_total: u16,
    pub central_directory_size: u32,
    pub central_directory_offset: u32,
    pub comment_length: u16,
    pub comment: Vec<u8>,
}

impl EndOfCentralDirectoryRecord {
    pub fn parse<R: Read + Seek>(io: &mut R) -> anyhow::Result<Self> {
        let disk_number = read_u16(io)?;
        let disk_of_central_directory = read_u16(io)?;
        let number_of_central_dir_entries_on_disk = read_u16(io)?;
        let number_of_central_dir_entries_total = read_u16(io)?;
        let central_directory_size = read_u32(io)?;
        let central_directory_offset = read_u32(io)?;
        let comment_length = read_u16(io)?;

        let comment = read_buf(io, comment_length as usize)?;

        Ok(Self {
            disk_number,
            disk_of_central_directory,
            number_of_central_dir_entries_on_disk,
            number_of_central_dir_entries_total,
            central_directory_size,
            central_directory_offset,
            comment_length,
            comment,
        })
    }

    pub fn write<W: Write + Seek>(&self, io: &mut W) -> anyhow::Result<()> {
        io.write_all(&END_OF_CENTRAL_DIRECTORY_MAGIC.to_le_bytes())?;
        io.write_all(&self.disk_number.to_le_bytes())?;
        io.write_all(&self.disk_of_central_directory.to_le_bytes())?;
        io.write_all(&self.number_of_central_dir_entries_on_disk.to_le_bytes())?;
        io.write_all(&self.number_of_central_dir_entries_total.to_le_bytes())?;
        io.write_all(&self.central_directory_size.to_le_bytes())?;
        io.write_all(&self.central_directory_offset.to_le_bytes())?;
        io.write_all(&self.comment_length.to_le_bytes())?;
        io.write_all(&self.comment)?;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CentralDirectoryEntry {
    pub version_made_by: u16,
    pub minimum_version: u16,
    pub flag: u16,
    pub compression_method: u16,
    pub last_modified_datetime: u32,
    pub crc32_of_uncompressed_data: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,

    pub filename_length: u16,
    pub extra_length: u16,
    pub comment_length: u16,

    pub disk_number_start: u16,
    pub internal_file_attribure: u16,
    pub external_file_attribure: u32,
    pub local_file_header_offset: u32,

    pub filename: Vec<u8>,
    pub extra: Vec<u8>,
    pub comment: Vec<u8>,
}

impl CentralDirectoryEntry {
    pub fn parse<R: Read + Seek>(io: &mut R) -> anyhow::Result<Self> {
        if read_u32(io)? != CENTRAL_DIRECTORY_MAGIC {
            anyhow::bail!("invalid central directory entry magic");
        }

        let version_made_by = read_u16(io)?;
        let minimum_version = read_u16(io)?;
        let flag = read_u16(io)?;
        let compression_method = read_u16(io)?;
        let last_modified_datetime = read_u32(io)?;
        let crc32_of_uncompressed_data = read_u32(io)?;
        let compressed_size = read_u32(io)?;
        let uncompressed_size = read_u32(io)?;
        let filename_length = read_u16(io)?;
        let extra_length = read_u16(io)?;
        let comment_length = read_u16(io)?;
        let disk_number_start = read_u16(io)?;
        let internal_file_attribure = read_u16(io)?;
        let external_file_attribure = read_u32(io)?;
        let local_file_header_offset = read_u32(io)?;
        let filename = read_buf(io, filename_length as usize)?;
        let extra = read_buf(io, extra_length as usize)?;
        let comment = read_buf(io, comment_length as usize)?;

        Ok(Self {
            version_made_by,
            minimum_version,
            flag,
            compression_method,
            last_modified_datetime,
            crc32_of_uncompressed_data,
            compressed_size,
            uncompressed_size,
            filename_length,
            extra_length,
            comment_length,
            disk_number_start,
            internal_file_attribure,
            external_file_attribure,
            local_file_header_offset,
            filename,
            extra,
            comment,
        })
    }

    pub fn write<W: Write + Seek>(&self, io: &mut W) -> anyhow::Result<()> {
        io.write_all(&CENTRAL_DIRECTORY_MAGIC.to_le_bytes())?;
        io.write_all(&self.version_made_by.to_le_bytes())?;
        io.write_all(&self.minimum_version.to_le_bytes())?;
        io.write_all(&self.flag.to_le_bytes())?;
        io.write_all(&self.compression_method.to_le_bytes())?;
        io.write_all(&self.last_modified_datetime.to_le_bytes())?;
        io.write_all(&self.crc32_of_uncompressed_data.to_le_bytes())?;
        io.write_all(&self.compressed_size.to_le_bytes())?;
        io.write_all(&self.uncompressed_size.to_le_bytes())?;
        io.write_all(&(self.filename.len() as u16).to_le_bytes())?;
        io.write_all(&(self.extra.len() as u16).to_le_bytes())?;
        io.write_all(&(self.comment.len() as u16).to_le_bytes())?;
        io.write_all(&self.disk_number_start.to_le_bytes())?;
        io.write_all(&self.internal_file_attribure.to_le_bytes())?;
        io.write_all(&self.external_file_attribure.to_le_bytes())?;
        io.write_all(&self.local_file_header_offset.to_le_bytes())?;

        io.write_all(&self.filename)?;
        io.write_all(&self.extra)?;
        io.write_all(&self.comment)?;

        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct LocalFileHeader {
    pub minimum_version: u16,
    pub flag: u16,
    pub compression_method: u16,
    pub last_modified_datetime: u32,
    pub crc32_of_uncompressed_data: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub filename_length: u16,
    pub extra_length: u16,
    // 26 bytes
    pub filename: Vec<u8>,
    pub extra: Vec<u8>,
}

impl LocalFileHeader {
    pub fn parse<R: Read + Seek>(io: &mut R) -> anyhow::Result<Self> {
        if read_u32(io)? != LOCAL_FILE_MAGIC {
            anyhow::bail!("invalid local file header magic");
        }

        let minimum_version = read_u16(io)?;
        let flag = read_u16(io)?;
        let compression_method = read_u16(io)?;
        let last_modified_datetime = read_u32(io)?;
        let crc32_of_uncompressed_data = read_u32(io)?;
        let compressed_size = read_u32(io)?;
        let uncompressed_size = read_u32(io)?;
        let filename_length = read_u16(io)?;
        let extra_length = read_u16(io)?;
        let filename = read_buf(io, filename_length as usize)?;
        let extra = read_buf(io, extra_length as usize)?;

        Ok(Self {
            minimum_version,
            flag,
            compression_method,
            last_modified_datetime,
            crc32_of_uncompressed_data,
            compressed_size,
            uncompressed_size,
            filename_length,
            extra_length,
            filename,
            extra,
        })
    }

    pub fn calc_header_size(&self) -> u32 {
        const FIXED_HEADER_SIZE: u32 = 30;

        FIXED_HEADER_SIZE + self.filename.len() as u32 + self.extra.len() as u32
    }

    pub fn is_directory(&self) -> bool {
        if self.uncompressed_size != 0 {
            return false;
        }

        if let Some(last_byte) = self.filename.last() {
            *last_byte == b'/' || *last_byte == b'\\'
        } else {
            false
        }
    }

    pub fn is_compressed(&self) -> bool {
        self.compression_method != 0
    }

    pub fn write_align<W: Write + Seek>(&self, io: &mut W, align_to: u32) -> anyhow::Result<()> {
        let current_pos = io.seek(std::io::SeekFrom::Current(0))? as u32;
        let expected_data_pos = current_pos + self.calc_header_size();
        let padding = if align_to <= 1 {
            0
        } else {
            ((align_to as u64 - (expected_data_pos % align_to) as u64) % align_to as u64) as usize
        };

        let padded_extra = {
            let mut v = self.extra.clone();
            v.extend(vec![0u8; padding as usize]);
            v
        };

        io.write_all(&LOCAL_FILE_MAGIC.to_le_bytes())?;
        io.write_all(&self.minimum_version.to_le_bytes())?;
        io.write_all(&self.flag.to_le_bytes())?;
        io.write_all(&self.compression_method.to_le_bytes())?;
        io.write_all(&self.last_modified_datetime.to_le_bytes())?;
        io.write_all(&self.crc32_of_uncompressed_data.to_le_bytes())?;
        io.write_all(&self.compressed_size.to_le_bytes())?;
        io.write_all(&self.uncompressed_size.to_le_bytes())?;
        io.write_all(&(self.filename.len() as u16).to_le_bytes())?;
        io.write_all(&(padded_extra.len() as u16).to_le_bytes())?;

        io.write_all(&self.filename)?;
        io.write_all(&padded_extra)?;

        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct DataDescriptor {
    pub crc32_of_uncompressed_data: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
}

#[derive(Debug)]
pub(crate) struct ZipEntry {
    pub central_directory_entry: CentralDirectoryEntry,
    pub local_file_header: LocalFileHeader,
    pub data_descriptor: Option<DataDescriptor>,

    pub data_offset: u64,
    pub local_file_header_offset: u64,
}

impl ZipEntry {
    pub fn from_centrai_directory_entry<R: Read + Seek>(
        io: &mut R,
        central_directory_entry: &CentralDirectoryEntry,
    ) -> anyhow::Result<Self> {
        let first_pos = io.seek(std::io::SeekFrom::Current(0))?;

        io.seek(std::io::SeekFrom::Start(
            central_directory_entry.local_file_header_offset as u64,
        ))?;

        let local_file_header = LocalFileHeader::parse(io)?;
        let data_offset = io.seek(std::io::SeekFrom::Current(0))?;

        if local_file_header.flag & 0x8 != 0 {
            anyhow::bail!("data descriptor is not supported");
        }

        io.seek(std::io::SeekFrom::Start(first_pos))?;

        Ok(Self {
            central_directory_entry: central_directory_entry.clone(),
            local_file_header,
            data_descriptor: None,
            data_offset,
            local_file_header_offset: central_directory_entry.local_file_header_offset as u64,
        })
    }
}

pub(crate) fn read_u16<R: Read>(io: &mut R) -> anyhow::Result<u16> {
    let mut buf = [0u8; 2];
    io.read_exact(&mut buf)?;
    Ok(u16::from_le_bytes(buf))
}

pub(crate) fn read_u32<R: Read>(io: &mut R) -> anyhow::Result<u32> {
    let mut buf = [0u8; 4];
    io.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

pub(crate) fn read_buf<R: Read>(io: &mut R, size: usize) -> anyhow::Result<Vec<u8>> {
    let mut buf = vec![0u8; size];
    io.read_exact(&mut buf)?;
    Ok(buf)
}
