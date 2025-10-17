use std::error::Error;
use std::net::IpAddr;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use lazy_static::lazy_static;

mod getopt;

lazy_static! {
    pub static ref GETOPT: getopt::Getopt = getopt::Getopt::cmdline();
}

// pub fn xor(s: &mut [u8], key: &[u8]) {
// }

pub fn xor(s: &mut Vec<u8>, key: &[u8]) {
    if key.len() > 0 {
        for (index, byte) in s.iter_mut().enumerate() {
            *byte ^= key[index % key.len()];
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    for s in &GETOPT.queries {
        let mut result = BASE64_STANDARD.decode(&s)?;
        xor(&mut result, &GETOPT.xor_key);
        if result.len() == 4 {
            let ip = IpAddr::from([result[0], result[1], result[2], result[3]]);
            println!("\"{}\" => {}", s, ip);
        } else {
            println!("{}: incorrect length", s);
        }
    }
    Ok(())
}
