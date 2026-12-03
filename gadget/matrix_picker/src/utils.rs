use std::io::{self, Write};
use std::io::Stdout;



pub fn ask(
    stdout: &Stdout,
) -> Result<String, io::Error> {
    let mut writer = stdout.lock();
    let mut input = String::new();
    writer.write_all(b"buf size: 5\n")?;
    writer.write_all(b">> ")?;
    writer.flush()?;

    io::stdin().read_line(&mut input)?;
    
    Ok(input.trim().to_owned())
}