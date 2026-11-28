use std::net::{TcpStream, SocketAddr};
use std::time::Duration;
fn main() {
    let timeout = Duration::from_millis(200);
    let mut tentativas = 0; /*aqui o "mut" para deixar a váriavel mutavel pois ela é alteravel*/
    let ip = "127.0.0.1";
    for porta in 1..=8010 /* Portas que vão ser vasculhadas pelo loop*/{
        tentativas = tentativas + 1;
        let endereco: SocketAddr = format!("{}:{}", ip, porta).parse().unwrap();
        match TcpStream::connect_timeout(&endereco,timeout) {
            Ok(_conexao)=>{
                println!("conectou com Sucesso !, porta {} ", porta);
            }
            Err(erro)=>{
                println!("Falhou! Motivo: {} ",erro);
            }
        }
    }
    println!("Suas tentativas {}",tentativas);

}
