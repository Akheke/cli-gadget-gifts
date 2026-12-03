use std::io::{self, Stdout, Write};

pub fn render_matrix(stdout: &Stdout, matrix: [[(u8, bool); 6]; 6]) -> io::Result<()> {
    let mut writer = stdout.lock();
    let mut row_char = String::new();
    let mut row_line = String::new();

    for _ in 1..4 {
        row_char.push(' ');
    }

    for c in 'a'..='f' {
        row_char.push(' ');
        row_char.push(c);
    }
    for _ in 1..16 {
        row_line.push('-');
    }
    row_line.push('\n');

    writer.write_all(row_char.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.write_all(row_line.as_bytes())?;

    let mut column = String::new();
    for (c, n) in ('A'..='F').zip(0..matrix.len()) {
        column.push(' ');
        column.push(c);
        column.push('|');
        for num in matrix[n].iter() {
            column.push(' ');
            column.push(num.0 as char);
        }
        column.push('\n');
    }
    writer.write_all(column.as_bytes())?;

    writer.flush()?;
    Ok(())
}

pub fn render_key(stdout: &Stdout, key: &[u8; 5]) -> io::Result<()> {
    let mut writer = stdout.lock();
    let mut output: [u8; 10] = [0; 10];
    for i in 0..key.len() {
        let index = i * 2 + 1;
        output[index] = 32; //space
    }
    for index in 0..key.len() {
        let val = key[index];
        output[index * 2] = val;
    }

    writer.write_all(b"    key: ")?;
    writer.write_all(&output)?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    Ok(())
}

pub fn render_sub_key(stdout: &Stdout, keys: [[u8; 3]; 2]) -> io::Result<()> {
    let mut writer = stdout.lock();
    for key in keys {
        let mut output: [u8;6] = [0;6];
        for i in 0..keys.len() {
            let index = i * 2 + 1;
            output[index] = 32; //space
        }
        for index in 0..key.len() {
            let val = key[index];
            output[index * 2] = val;
        }
        writer.write_all(b"sub_key: ")?;
        writer.write_all(&output)?;
        writer.write_all(b"\n")?;
        writer.flush()?;
    }
    Ok(())
}

pub fn render_result(stdout: &Stdout, result: [bool;3]) -> io::Result<()> {
    let mut writer = stdout.lock();
    
    writer.write_all(b"\n\n==== result ====\n\n")?;

    //render main_key
    writer.write_all(b"main_key: ")?;
    if result[0] {
        writer.write_all(b"success")?;
    } else {
        writer.write_all(b"failed")?;
    }
    writer.write_all(b"\n")?;

    //render first_sub_key
    writer.write_all(b"sub_key[0]: ")?;
    if result[1] {
        writer.write_all(b"success")?;
    } else {
        writer.write_all(b"failed")?;
    }
    writer.write_all(b"\n")?;

    //render second_sub_key
    writer.write_all(b"sub_key[1]: ")?;
    if result[2] {
        writer.write_all(b"success")?;
    } else {
        writer.write_all(b"failed")?;
    }
    writer.write_all(b"\n")?;

    //render message
    writer.write_all(b"\n\n")?;
    if result[0] && (!result[1] && !result[2]) {
        writer.write_all(b"Next, let's try going after the sub_keys,too!")?;
    } else if result[0] && (result[1] || result[2]) && (result[1] != result[2]) {
        writer.write_all(b"Are you interested in \"Perfect Clear\"")?;
    } else if result[0] && result[1] && result[2] {
        writer.write_all(b"good pick :)")?;
    } else {
        writer.write_all(b":(")?;
    }

    writer.flush()?;

    Ok(())
}