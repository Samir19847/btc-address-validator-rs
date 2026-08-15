use std::{hash::Hash, io};
use std::io::Write;
use sha2::{Sha256, Digest};


fn main() {
    fn LeerEntrada()->String{
        let mut entrada:String=String::new();
        io::stdout().flush().expect("Error en el forzamiento del búfer.");
        io::stdin().read_line(&mut entrada).expect("Error en la lectura de la línea.");
        entrada.trim().to_string()
    }
    print!("Por favor, ingrese su billetera de bitcoin: ");
    let direccion=LeerEntrada();
    println!();
    fn alfabeto_valido(direccion: &str) -> bool {
        let alfabeto = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
        direccion.chars().all(|c| alfabeto.contains(c))
    }
    let booleano:bool=alfabeto_valido(&direccion);
    if booleano == true {
        let resultado: Result<Vec<u8>, bs58::decode::Error> = bs58::decode(direccion).into_vec();
        match resultado {
            Ok(bytes) => {
                println!("Decodificado correctamente: {:?} bytes", bytes.len());
                if bytes.len()==25{
                    let (datos, checksum) = bytes.split_at(21);
                    println!("Datos: {:?}", datos);
                    println!();
                    println!("Checksum: {:?}", checksum);
                    let mut hash1=Sha256::new();
                    let mut hash2=Sha256::new();
                    hash1.update(datos);
                    let resultado1= hash1.finalize(); 
                    hash2.update(&resultado1);
                    let resultado2=hash2.finalize();
                    let (checksum_calculado, _resto) = resultado2.split_at(4);
                    println!("Checksum calculado: {:?}", checksum_calculado);
                    println!();
                    if checksum == checksum_calculado {
                        println!("✅ La dirección es válida.");
                    } else {
                        println!("❌ La dirección es inválida.\nChecksum no coincide.");
                    }
                    }
                    else if bytes.len()>25{
                        println!("Error, su dirección de billetera supera los 25 bytes esperados.");
                    }
                    else{
                        println!("Error, su dirección de billetera no superó los 25 bytes esperados.");
                    }
            }
            Err(_) => {
                println!("Error al decodificar la dirección.");
                return;
            }
        }
    } else {
        println!();
        println!("Su dirección de bitcoin es inválida."); return;
    }
            
        
 

    
}
