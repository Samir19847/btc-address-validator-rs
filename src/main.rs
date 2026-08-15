use std::io;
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
                    println!("Checksum: {:?}", checksum);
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
