use std::fs::File;
use std::io::{Read, Result, Write, stdout};

fn copy_data<R: Read, W: Write>(mut input: R, mut output: W) -> Result<()> {
    std::io::copy(&mut input, &mut output)?;
    Ok(())
}

fn copy_files() -> Result<()> {
    std::fs::write("f_src.txt", "Test data!")?;

    let f_inp = File::open("f_src.txt")?;
    let f_out = File::create("f_dst.txt")?;

    copy_data(f_inp, f_out)?;

    println!("Dst content: {}", std::fs::read_to_string("f_dst.txt")?);

    Ok(())
}

fn copy_vector() -> Result<()> {
    std::fs::write("f_vector.txt", "Line 1\nLine 2\nLine 3\nLine 4\nLine 5\n")?;
    let input = File::open("f_vector.txt")?;

    let mut buffer = Vec::new();
    copy_data(input, &mut buffer)?; // a Vec<u8> itself doesn't implement Write, but &mut Vec<u8> does

    println!("Buffer content (u8): {:?}", buffer);
    println!("Buffer content (str): {}", String::from_utf8_lossy(&buffer));

    Ok(())
}

fn copy_string() -> Result<()> {
    let input = "Hello, world!";
    let mut output = Vec::new();

    copy_data(input.as_bytes(), &mut output)?;

    println!("Output content (u8): {:?}", output);
    println!("Output content (str): {}", String::from_utf8_lossy(&output));

    Ok(())
}

fn copy_file_to_stdout() -> Result<()> {
    std::fs::write("stdout_file.txt", "\nHello from stdout_file.txt!\n")?;
    let input = File::open("stdout_file.txt")?;

    let stdout = stdout();
    let mut handle = stdout.lock();

    copy_data(input, &mut handle)?;

    Ok(())
}

fn copy_stdin_to_file() -> Result<()> {
    println!("Please enter some text (Ctrl+D to end input):");

    let mut input = std::io::stdin();
    let mut output = File::create("stdin_file.txt")?;

    copy_data(&mut input, &mut output)?;

    drop(output); // Ensure the file is closed before reading

    println!(
        "Data copied from stdin to stdin_file.txt: {}",
        std::fs::read_to_string("stdin_file.txt")?
    );

    Ok(())
}

pub fn run() {
    // File, Stdin, &[u8] implement Read
    // File, Stdout, &mut Vec<u8> implement Write

    copy_files().unwrap();
    copy_vector().unwrap();
    copy_string().unwrap();
    copy_file_to_stdout().unwrap();
    copy_stdin_to_file().unwrap();
}
