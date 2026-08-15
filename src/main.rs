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
    let direccion=LeerEntrada();

    fn alfabeto_valido(direccion: &str) -> bool {
        let alfabeto = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
        direccion.chars().all(|c| alfabeto.contains(c))
    }
}
