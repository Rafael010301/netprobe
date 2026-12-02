/*Tentativa de explicar o código */


use std::net::{TcpStream, SocketAddr};
use std::time::Duration;
use std::env;
use std::sync::Arc;
use std::thread;
use std::sync::mpsc;
fn main() {
    let mut tentativas = 0; /*aqui o "mut" para deixar a váriavel mutavel pois ela é alteravel*/
    let args: Vec<String> = env::args().collect();
    let ip = match args.get(1) {
        Some(valor) => valor,
        None =>{
            println!("uso correto: netprobe <IP>");
            return;
        }
    };

    let ip_compartilhado = Arc::new(ip.clone());
    let timeout = Duration::from_millis(200);
    let(tx, rx) = mpsc::channel();
    for i in 0..100 /* porta_abertas que vão ser vasculhadas pelo loop*/{
        let tx_clone= tx.clone();
        let ip_clone = Arc::clone(&ip_compartilhado);
        thread::spawn(move || {
            let mut porta = i + 1 ;
                while porta <= 8010 {
                    let endereco: SocketAddr = format!("{}:{}", ip_clone, porta).parse().unwrap();

                    if TcpStream::connect_timeout(&endereco, timeout).is_ok(){
                        tx_clone.send(porta).unwrap();
                    }
                    porta += 100;
            }
        });
    }
    drop(tx);

    for porta_aberta in rx{
        tentativas += 1;
        println!("Conectou com sucesso Porta: {}", porta_aberta);
    }

    println!("Suas tentativas bem sucedidas {}",tentativas);
}
