use std::net::{TcpStream, SocketAddr};
use std::time::Duration;
use std::env;
fn main() {
    let args: Vec<String> = env::args().collect();
    let timeout = Duration::from_millis(200);
    let mut tentativas = 0; /*aqui o "mut" para deixar a váriavel mutavel pois ela é alteravel*/
    let ip = match args.get(1) {
        Some(valor) => valor,
        None =>{
            println!("uso correto: netprobe <IP>");
            return;
        }
    };
    for porta in 1..=8010 /* Portas que vão ser vasculhadas pelo loop*/{
        let endereco: SocketAddr = format!("{}:{}", ip, porta).parse().unwrap();
        match TcpStream::connect_timeout(&endereco,timeout) {
            Ok(_conexao)=>{
                tentativas = tentativas + 1;
                println!("conectou com Sucesso !, porta {} ", porta);
            }
            Err(_) =>{}
        }
    }
    println!("Suas tentativas bem sucedidas {}",tentativas);
}
