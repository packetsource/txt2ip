use std::error::Error;
use std::env;
use std::process;
use hex::FromHex;

#[derive(Debug)]
pub struct Getopt {
    pub verbose: bool,
    pub xor_key: Vec<u8>,
    pub queries: Vec<String>
}



/* Chappell's lightweight getopt() for rust */
impl Getopt {
    pub fn usage() {
        eprintln!("Usage: txt2ip [-x key] [queries]");
        eprintln!("       express key in hexadecimal, no 0x prefix");
        process::exit(1);
    }
    pub fn cmdline() -> Getopt {
        let mut getopt = Getopt {
            verbose: false,
            xor_key: vec![],
            queries: vec![],
        };

        let mut args = env::args();
        args.next(); // blow off the first argument
        while let Some(a) = args.next() {
            getopt.queries.push(match a.as_str() {
                "-v" => {
                    getopt.verbose = true;
                    continue;
                }
                "-x" => {
                    getopt.xor_key = Vec::<u8>::from_hex(&args.next()
                        .expect("expected XOR key")
                    ).expect("expected XOR key encoded in valid hexadecimal");
                    continue;
                }
                "-h" => {
                    Self::usage();
                    break;
                }
                "-?" => {
                    Self::usage();
                    break;
                }
                _ => a,
            })
        }
        getopt
    }
}

