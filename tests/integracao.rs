use ara173::{grafico, json, nucleo};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::time::Duration;

#[test]
fn classifica_emocoes() {
    assert_eq!(nucleo::classificar_emocao("Isso é um absurdo!!"), "irritado");
    assert_eq!(nucleo::classificar_emocao("preciso urgente, estou preocupado"), "ansioso");
    assert_eq!(nucleo::classificar_emocao("não entendi, como assim?"), "confuso");
    assert_eq!(nucleo::classificar_emocao("obrigado pelo atendimento"), "neutro");
}

#[test]
fn resposta_humanizada_nota_alta_e_defensiva_baixa() {
    let r = nucleo::demo();
    let irritado = r.casos.iter().find(|c| c.emocao == "irritado").unwrap();
    assert!(irritado.nota >= 65, "nota {}", irritado.nota);
    let defensiva = r.casos.iter().find(|c| !c.alertas.is_empty()).unwrap();
    assert!(defensiva.nota < 40, "nota {}", defensiva.nota);
    assert_eq!(defensiva.tom, 0);
}

#[test]
fn fila_ordenada_por_prioridade() {
    let r = nucleo::demo();
    for par in r.casos.windows(2) {
        assert!(par[0].prioridade >= par[1].prioridade);
    }
    assert_eq!(r.casos[0].emocao, "irritado");
}

#[test]
fn urgencia_invalida_falha() {
    let caso = nucleo::Caso {
        cliente: "oi".into(),
        resposta: "olá".into(),
        urgencia: 9,
    };
    assert!(nucleo::avaliar_caso(&caso).is_err());
}

#[test]
fn json_aninhado_e_erros() {
    let v = json::parse(r#"{"casos":[{"cliente":"oi \"tudo\" bem","urgencia":3}]}"#).unwrap();
    let casos = nucleo::casos_de_json(&v).unwrap();
    assert_eq!(casos[0].cliente, "oi \"tudo\" bem");
    assert!(json::parse("{quebrado").is_err());
    assert!(json::parse("{} lixo").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(nucleo::relatorio_demo(), nucleo::relatorio_demo());
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("Atendimento Humanizado"));
    assert!(nucleo::relatorio_demo().contains("Nota média"));
}

struct ServidorTeste(Child, u16);
impl Drop for ServidorTeste {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut f = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    f.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    f.write_all(pedido.as_bytes()).unwrap();
    let mut resp = String::new();
    f.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_pagina_demo_post_e_erros() {
    let porta = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let filho = Command::new(env!("CARGO_BIN_EXE_ara173"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .unwrap();
    let _srv = ServidorTeste(filho, porta);
    // espera o servidor aceitar conexões
    let mut pronto = false;
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            pronto = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(pronto, "servidor não subiu");

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains(r#"{"ok":true,"agente":"ara173","porta":1730}"#), "{health}");

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Treinar com cliente difícil"), "página sem herói");

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("nota_media"), "{demo}");

    let corpo = r#"{"casos":[{"cliente":"Isso é um absurdo!!","resposta":"Sinto muito, entendo. Vou resolver hoje e te aviso.","urgencia":5}]}"#;
    let post = pedir(
        porta,
        &format!(
            "POST /api/avaliar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("irritado"), "{post}");

    let quebrado = pedir(
        porta,
        "POST /api/avaliar HTTP/1.1\r\nHost: x\r\nContent-Length: 9\r\n\r\n{quebrado",
    );
    assert!(quebrado.contains("400"), "{quebrado}");

    let nao_achei = pedir(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nao_achei.contains("404"), "{nao_achei}");
}
