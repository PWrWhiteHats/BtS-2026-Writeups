use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use std::io::{self, Write};
use std::num::Wrapping;
use scryer_prolog::{Machine, MachineBuilder};
use scryer_prolog::LeafAnswer::LeafAnswer;
use cryptify::encrypt_string;

fn get_flag(pass: &str) -> Option<String> {
    let mut m : Machine = MachineBuilder::default().build();
    let code = encrypt_string!("
        x(0x33). x(0xba). x(0x63). x(0x82).
        x(0x0d). x(0x6b). x(0x49). x(0x88).
        x(0x73). x(0xa3). x(0x46). x(0xb2).
        x(0x3e). x(0x76). x(0x27). x(0x90).
        x(0x08). x(0x80). x(0x39). x(0x8d).
        x(0x28). x(0xe7). x(0xb3). x(0xbe).
        x(0x63). x(0xf7). x(0x2d). x(0x38).
        x(0x40). x(0x27). x(0xf4). x(0xdc).
    ");
    m.test_load_string(code.as_str());

    let salt = b"UltraSecretSalt";
    let iterations = 100_000;
    let mut key = [0u8; 32];
    let mut key2 = [0u8; 32];

    let byt = pass.as_bytes();

    pbkdf2_hmac::<Sha256>(byt, salt, iterations/2, &mut key);

    let mut acc = Wrapping::<u8>(255);
    for i in 0..32 {
        if(acc.0 % 2u8 == 1) {
            acc *= 7 + byt[0];
            acc *= byt[1] + key[acc.0 as usize % key.len()] + byt[2];
        } else {
            acc *= i + 1;
            acc *= i + 1;
            acc *= key[0];
        }
        key[i as usize] = key[i as usize] + i + byt[3];
        key[i as usize] ^= byt[(key[i as usize] % (byt.len() as u8)) as usize];
        key[i as usize] ^= 0x33;
        acc += salt[(i as usize) % (salt.len())]
    }

    pbkdf2_hmac::<Sha256>(key.as_slice(), salt, iterations/4, &mut key2);

    let mut exp : [u8; 32] = [0u8; 32];
    let mut  ei = 0usize;
    for x in m.run_query("x(X)."){
        let y = x.expect("Query not OK");
        let bind = match y {
            scryer_prolog::LeafAnswer::LeafAnswer { bindings, .. } => {
                bindings
            }
            scryer_prolog::LeafAnswer::True => { panic!("True???") }
            scryer_prolog::LeafAnswer::False => { panic!("False ???") }
            scryer_prolog::LeafAnswer::Exception(_) => { panic!("Exception???") }
        };

        let byte = match &bind["X"] {
            scryer_prolog::Term::Integer(x) => x.to_f32().unwrap().abs() as u8,
            _ => { panic!("Weird term") }
        };

        // println!("{:?}", byte);
        if(ei < 32) {
            exp[ei] = byte;
            ei += 1;
        } else {
            break;
        }
    }

    let mut match_cnt = 0;
    for i in 0..32 {
        if exp[i] != key[i] {
            return None;
        } else {
            match_cnt += 1;
        }
    }
    if match_cnt == 32 {
        return Some(pass.to_string());
    } else {
        panic!("Should never happen");
    }
}

fn main() {
    print!("Enter a password: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let password = input.trim();

    let flag = get_flag(password);

    match flag {
        None => {
            println!("Invalid password — no flag!")
        },
        Some(flag) => {
            println!("Flag: {}", flag);
        }
    }

    println!("Thanks for playing!");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_valid_password() {
        let expected = "BtSCTF{OpEn_Th3_sAuCe_trRyfIjndpas}".to_string();
        let flag = get_flag("BtSCTF{OpEn_Th3_sAuCe_trRyfIjndpas}").expect("Should return flag");
        assert_eq!(expected, flag);
    }
    #[test]
    fn test_wrong_password() {
        let pass = "Gibberish";
        let maybe_flag = get_flag(pass);
        assert!(match maybe_flag {
            Some(_) => false,
            None => true
        });
    }
}
