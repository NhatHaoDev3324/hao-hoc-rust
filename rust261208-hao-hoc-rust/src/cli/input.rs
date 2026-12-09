use std::io::{self, BufRead, ErrorKind, Write};

pub(crate) struct Console<R, W> {
    input: R,
    pub(crate) output: W,
    line: String,
}

impl<R: BufRead, W: Write> Console<R, W> {
    pub(crate) fn new(input: R, output: W) -> Self {
        Self {
            input,
            output,
            line: String::new(),
        }
    }

    pub(crate) fn read(&mut self, prompt: &str) -> io::Result<&str> {
        write!(self.output, "{prompt}")?;
        self.output.flush()?;
        self.line.clear();
        if self.input.read_line(&mut self.line)? == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        Ok(self.line.trim())
    }

    pub(crate) fn ask<T>(
        &mut self,
        prompt: &str,
        error_message: &str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> io::Result<T> {
        loop {
            if let Some(value) = parse(self.read(prompt)?) {
                return Ok(value);
            }
            writeln!(self.output, "{error_message}")?;
        }
    }
}
