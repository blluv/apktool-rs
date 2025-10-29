use std::fs::File;

use apktool;

fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let file = File::open("input.zip")?;
    let mut file2 = File::create("output.zip")?;

    apktool::zipalign::dosomething(file, &mut file2)?;

    Ok(())
}
