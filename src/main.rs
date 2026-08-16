use core::fmt;
use std::{hash::Hash, io};
use std::io::Write;
use sha2::{Sha256, Digest};
use std::fmt::Display;

use crate::Errores::{AlfabetoInválido, FallaDecodificación};

enum Errores {
  AlfabetoInválido,
  FallaDecodificación,
  LongitudDistinta(usize),
  Checksumnocoincide,  
}

impl fmt::Display for Errores{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self{
            Errores::AlfabetoInválido=>write!(f,"La dirección contiene caracteres fuera del alfabeto Base58."),
            Errores::FallaDecodificación=>write!(f,"No se pudo decodificar la dirección."),
            Errores::LongitudDistinta(n)=>write!(f,"La dirección tiene {} bytes, se esperaban 25 bytes.",n),
            Errores::Checksumnocoincide=>write!(f,"El checsum no coincide, la dirección es inválida."),
        }
    }
}
fn validar_direccion(direccion: &str) -> Result<(), Errores> {
    let alfabeto = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    if !direccion.chars().all(|c| alfabeto.contains(c)) {
        return Err(Errores::AlfabetoInválido);
    }
    let bytes = bs58::decode(direccion)
        .into_vec()
        .map_err(|_| Errores::FallaDecodificación)?;
    if bytes.len() != 25 {
        return Err(Errores::LongitudDistinta(bytes.len()));
    }
    let (datos, checksum) = bytes.split_at(21);
    let mut hash1 = Sha256::new();
    hash1.update(datos);
    let resultado1 = hash1.finalize();
    let mut hash2 = Sha256::new();
    hash2.update(&resultado1);
    let resultado2 = hash2.finalize();
    let (checksum_calculado, _resto) = resultado2.split_at(4);
    if checksum == checksum_calculado {
        Ok(())
    } else {
        Err(Errores::Checksumnocoincide)
    }
}
fn main() {
    fn LeerEntrada()->String{
        let mut entrada:String=String::new();
        io::stdout().flush().expect("Error en el forzamiento del búfer.");
        io::stdin().read_line(&mut entrada).expect("Error en la lectura de la línea.");
        entrada.trim().to_string()
    }
    loop{
    print!("Por favor, ingrese su billetera de bitcoin: ");
    let direccion=LeerEntrada();
    println!();
    match validar_direccion(&direccion) {
        Ok(_) => {println!("La dirección es válida."); break;
    },
        Err(e) => println!("Error: {}", e),
    }
}
}
