use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Result, Write};

fn file_write1() -> Result<()> {
    fs::write("file1.txt", "Hello from file1!")?;
    Ok(())
}

fn file_write2() -> Result<()> {
    let mut file = File::create("file2.txt")?;
    file.write_all(b"Hello from file2!")?;
    Ok(())
}

fn file_append() -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("file1.txt")?;
    writeln!(file, "\nAppended line to file1.")?;
    drop(file); // Ensure the file is closed before reading

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("file2.txt")?;
    writeln!(file, "\nAppended line to file2.")?;
    Ok(())
}

fn file_read1() -> Result<()> {
    let content1 = fs::read_to_string("file1.txt")?;
    println!("Content of file1.txt:\n{}", content1);
    Ok(())
}

fn file_read2() -> Result<()> {
    let file = File::open("file2.txt")?;
    let reader = BufReader::new(file);
    println!("Content of file2.txt:");
    for line in reader.lines() {
        println!("{}", line?);
    }
    Ok(())
}

pub fn run() {
    file_write1().unwrap();
    file_write2().unwrap();
    file_append().unwrap();
    file_read1().unwrap();
    file_read2().unwrap();
}
