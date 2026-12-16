//! Núcleo do ARA 173 — Atendimento Humanizado.
//! Avalia respostas a clientes difíceis (acolhimento, clareza,
//! resolução e tom sem defensividade), classifica a emoção de quem
//! escreveu e ordena a fila por prioridade. Só stdlib, offline.

use crate::json::{self, Valor};

const ACOLHIMENTO: &[&str] = &[
    "entendo", "sinto muito", "obrigado por", "obrigada por", "compreendo",
    "imagino", "você tem razão", "desculpe", "lamento",
];
const CLAREZA: &[&str] = &[
    "até ", "prazo", "passo", "primeiro", "em seguida", "hoje", "amanhã",
    "horas", "dias úteis", "protocolo",
];
const RESOLUCAO: &[&str] = &[
    "vou ", "já ", "resolv", "reembolso", "troca", "reenviar", "corrigir",
    "acompanhar", "te aviso", "solução",
];
const DEFENSIVO: &[&str] = &[
    "culpa sua", "você que", "não é problema", "acalme-se", "calma aí",
    "não posso fazer nada", "isso não é comigo", "reclamação sem sentido",
];

#[derive(Debug, Clone)]
pub struct Caso {
    pub cliente: String,
    pub resposta: String,
    pub urgencia: i64, // 1..5
}

#[derive(Debug, Clone)]
pub struct Avaliacao {
    pub cliente: String,
    pub emocao: String,
    pub urgencia: i64,
    pub prioridade: i64,
    pub nota: i64,
    pub nivel: String,
    pub acolhimento: i64,
    pub clareza: i64,
    pub resolucao: i64,
    pub tom: i64,
    pub alertas: Vec<String>,
    pub dicas: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub casos: Vec<Avaliacao>, // ordenados por prioridade
    pub nota_media: i64,
    pub resumo: String,
}

pub fn classificar_emocao(texto: &str) -> &'static str {
    let t = texto.to_lowercase();
    let irritado = ["absurdo", "vergonha", "nunca mais", "péssimo", "inaceitável", "!!"]
        .iter().filter(|p| t.contains(*p)).count();
    let ansioso = ["urgente", "preciso", "quando", "ansioso", "preocupado", "atrasado"]
        .iter().filter(|p| t.contains(*p)).count();
    let confuso = ["não entendi", "como assim", "confuso", "não sei", "?"]
        .iter().filter(|p| t.contains(*p)).count();
    if irritado >= ansioso && irritado >= confuso && irritado > 0 {
        "irritado"
    } else if ansioso >= confuso && ansioso > 0 {
        "ansioso"
    } else if confuso > 0 {
        "confuso"
    } else {
        "neutro"
    }
}

fn pontos(texto: &str, marcadores: &[&str], por_acerto: i64, teto: i64) -> i64 {
    let acertos = marcadores.iter().filter(|m| texto.contains(*m)).count() as i64;
    (acertos * por_acerto).min(teto)
}

pub fn avaliar_caso(caso: &Caso) -> Result<Avaliacao, String> {
    if caso.cliente.trim().is_empty() {
        return Err("caso precisa da mensagem do cliente".to_string());
    }
    if !(1..=5).contains(&caso.urgencia) {
        return Err(format!("urgência deve ficar entre 1 e 5 (veio {})", caso.urgencia));
    }
    let r = caso.resposta.to_lowercase();
    let acolhimento = pontos(&r, ACOLHIMENTO, 12, 30);
    let clareza = pontos(&r, CLAREZA, 9, 25);
    let resolucao = pontos(&r, RESOLUCAO, 9, 25);
    let mut tom = 20i64;
    let mut alertas = Vec::new();
    for m in DEFENSIVO {
        if r.contains(m) {
            tom -= 10;
            alertas.push(format!(
                "tom defensivo: \"{m}\" coloca o cliente como adversário"
            ));
        }
    }
    let tom = tom.max(0);
    let mut dicas = Vec::new();
    if acolhimento < 15 {
        dicas.push("comece acolhendo: nomeie o sentimento antes de explicar".to_string());
    }
    if clareza < 12 {
        dicas.push("dê clareza: próximo passo, prazo concreto e protocolo".to_string());
    }
    if resolucao < 12 {
        dicas.push("mostre a resolução: o que você já fez e o que fará agora".to_string());
    }
    if dicas.is_empty() {
        dicas.push("resposta humanizada completa: acolhe, esclarece e resolve".to_string());
    }
    let nota = acolhimento + clareza + resolucao + tom;
    let nivel = if nota >= 85 {
        "exemplar"
    } else if nota >= 65 {
        "humanizada"
    } else if nota >= 40 {
        "em construção"
    } else {
        "fria ou defensiva"
    }
    .to_string();
    let emocao = classificar_emocao(&caso.cliente);
    let peso_emocao = match emocao {
        "irritado" => 30,
        "ansioso" => 20,
        "confuso" => 10,
        _ => 0,
    };
    Ok(Avaliacao {
        cliente: caso.cliente.clone(),
        emocao: emocao.to_string(),
        urgencia: caso.urgencia,
        prioridade: caso.urgencia * 14 + peso_emocao,
        nota,
        nivel,
        acolhimento,
        clareza,
        resolucao,
        tom,
        alertas,
        dicas,
    })
}

pub fn analisar(casos: &[Caso]) -> Result<Resultado, String> {
    let mut avaliacoes = Vec::new();
    for c in casos {
        avaliacoes.push(avaliar_caso(c)?);
    }
    avaliacoes.sort_by(|a, b| b.prioridade.cmp(&a.prioridade));
    let nota_media = if avaliacoes.is_empty() {
        0
    } else {
        avaliacoes.iter().map(|a| a.nota).sum::<i64>() / avaliacoes.len() as i64
    };
    let resumo = format!(
        "{} caso(s) na fila, nota média {}/100{}",
        avaliacoes.len(),
        nota_media,
        avaliacoes
            .first()
            .map(|a| format!(" · atender primeiro: cliente {} (prioridade {})", a.emocao, a.prioridade))
            .unwrap_or_default()
    );
    Ok(Resultado {
        casos: avaliacoes,
        nota_media,
        resumo,
    })
}

pub fn casos_de_json(v: &Valor) -> Result<Vec<Caso>, String> {
    let lista = v
        .get("casos")
        .and_then(|c| c.lista())
        .ok_or("entrada precisa de \"casos\": [...]")?;
    let mut casos = Vec::new();
    for item in lista {
        casos.push(Caso {
            cliente: item
                .get("cliente")
                .and_then(|x| x.texto())
                .unwrap_or("")
                .to_string(),
            resposta: item
                .get("resposta")
                .and_then(|x| x.texto())
                .unwrap_or("")
                .to_string(),
            urgencia: item.get("urgencia").and_then(|x| x.numero()).unwrap_or(3.0) as i64,
        });
    }
    Ok(casos)
}

pub fn resultado_json(r: &Resultado) -> String {
    let casos: Vec<String> = r
        .casos
        .iter()
        .map(|a| {
            format!(
                "{{\"cliente\":{},\"emocao\":{},\"urgencia\":{},\"prioridade\":{},\"nota\":{},\"nivel\":{},\"componentes\":{{\"acolhimento\":{},\"clareza\":{},\"resolucao\":{},\"tom\":{}}},\"alertas\":[{}],\"dicas\":[{}]}}",
                json::texto(&a.cliente),
                json::texto(&a.emocao),
                a.urgencia,
                a.prioridade,
                a.nota,
                json::texto(&a.nivel),
                a.acolhimento,
                a.clareza,
                a.resolucao,
                a.tom,
                a.alertas.iter().map(|x| json::texto(x)).collect::<Vec<_>>().join(","),
                a.dicas.iter().map(|x| json::texto(x)).collect::<Vec<_>>().join(","),
            )
        })
        .collect();
    format!(
        "{{\"casos\":[{}],\"nota_media\":{},\"resumo\":{}}}",
        casos.join(","),
        r.nota_media,
        json::texto(&r.resumo)
    )
}

pub fn casos_demo() -> Vec<Caso> {
    vec![
        Caso {
            cliente: "Isso é um absurdo!! Meu pedido atrasou de novo, nunca mais compro aqui".into(),
            resposta: "Sinto muito pelo atraso, entendo a sua frustração e você tem razão em cobrar. \
                       Já reenviar o pedido hoje com prioridade, protocolo 4821, e te aviso a cada passo até amanhã."
                .into(),
            urgencia: 5,
        },
        Caso {
            cliente: "Preciso do reembolso urgente, estou preocupado com a fatura".into(),
            resposta: "Acalme-se, isso não é problema meu, você que pediu errado.".into(),
            urgencia: 4,
        },
        Caso {
            cliente: "Não entendi como funciona a troca, pode explicar?".into(),
            resposta: "Obrigado por perguntar! Primeiro você posta o item, em seguida a gente confirma \
                       o recebimento e libera a troca em até 3 dias úteis. Vou acompanhar e te aviso."
                .into(),
            urgencia: 2,
        },
        Caso {
            cliente: "Quando meu pedido chega? Estou ansioso".into(),
            resposta: "Entendo a ansiedade. Ele sai hoje e chega em até 2 dias úteis; vou acompanhar e te aviso quando sair para entrega.".into(),
            urgencia: 3,
        },
    ]
}

pub fn demo() -> Resultado {
    analisar(&casos_demo()).expect("demo válida")
}

pub fn relatorio_demo() -> String {
    let r = demo();
    let mut s = String::from(
        "ARA 173 — Atendimento Humanizado · demo offline (referência 2026-12-16, dados fictícios)\n",
    );
    for a in &r.casos {
        s.push_str(&format!(
            "Cliente {} (urgência {}, prioridade {}): resposta {}/100 ({})\n  \"{}\"\n",
            a.emocao, a.urgencia, a.prioridade, a.nota, a.nivel, a.cliente
        ));
        for alerta in &a.alertas {
            s.push_str(&format!("  ⚠ {alerta}\n"));
        }
    }
    s.push_str(&format!("Nota média das respostas: {}/100\n", r.nota_media));
    s.push_str(&format!("Resumo: {}\n", r.resumo));
    s
}
