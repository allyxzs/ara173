//! ARA 173 — Atendimento Humanizado (CLI + servidor local 127.0.0.1:1730).

use ara173::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const PORTA: u16 = 1730;
const AJUDA: &str = "\
ARA 173 Atendimento Humanizado — acolhimento, clareza e resolução de conflitos.

Uso: ara173 <comando> [opções]

Comandos:
  demo                          demonstração offline determinística
  avaliar ARQUIVO.json          avalia casos e ordena a fila (JSON)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:1730
  --version / --help

Tudo local e privado: servidor só em 127.0.0.1, sem rede externa, sem telemetria.
";

fn avaliar_arquivo(caminho: &str) -> Result<String, String> {
    let conteudo =
        std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))?;
    let valor = json::parse(&conteudo)?;
    let casos = nucleo::casos_de_json(&valor)?;
    let resultado = nucleo::analisar(&casos)?;
    Ok(nucleo::resultado_json(&resultado))
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    // Lê cabeçalho e depois o corpo conforme Content-Length (até 1 MiB).
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if fim_cabecalho.is_none() {
                    if let Some(pos) = dados.windows(4).position(|j| j == b"\r\n\r\n") {
                        fim_cabecalho = Some(pos + 4);
                        let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                        for linha in cab.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = fim_cabecalho {
                    if dados.len() >= fim + tamanho_corpo.min(1024 * 1024) {
                        break;
                    }
                }
                if dados.len() > 1024 * 1024 + 65536 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara173\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::resultado_json(&nucleo::demo()),
        ),
        ("POST", "/api/avaliar") => {
            let resultado = json::parse(corpo)
                .and_then(|v| nucleo::casos_de_json(&v))
                .and_then(|casos| nucleo::analisar(&casos));
            match resultado {
                Ok(r) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &nucleo::resultado_json(&r),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", json::texto(&e)),
                ),
            }
        }
        (_, "/api/avaliar") => responder(
            &mut fluxo,
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "{\"erro\":\"use POST nesta rota\"}",
        ),
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui ouvir em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 173 — Atendimento Humanizado em http://127.0.0.1:{porta} (só nesta máquina)");
    for fluxo in ouvinte.incoming() {
        if let Ok(f) = fluxo {
            std::thread::spawn(move || atender(f));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resultado: Result<(), String> = match cmd {
        "--help" | "-h" | "ajuda" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "-v" | "versao" => {
            println!("ARA 173 Atendimento Humanizado {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "demo" => {
            print!("{}", nucleo::relatorio_demo());
            Ok(())
        }
        "avaliar" => match args.get(1) {
            Some(caminho) => avaliar_arquivo(caminho).map(|s| println!("{s}")),
            None => Err("informe o arquivo JSON (ex.: exemplo/atendimento-exemplo.json)".into()),
        },
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(destino, grafico::grafico_svg())
                .map(|_| println!("gráfico gravado em {destino}"))
                .map_err(|e| format!("não gravei {destino}: {e}"))
        }
        "serve" | "servir" => {
            let porta = if args.get(1).map(|s| s.as_str()) == Some("--porta") {
                args.get(2).and_then(|s| s.parse().ok()).unwrap_or(PORTA)
            } else {
                args.get(1).and_then(|s| s.parse().ok()).unwrap_or(PORTA)
            };
            servir(porta)
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            return ExitCode::from(2);
        }
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
