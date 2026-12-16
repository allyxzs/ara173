//! Gráfico SVG determinístico gerado pelo próprio código a partir da demo.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let r = nucleo::demo();
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" viewBox=\"0 0 760 400\">\n",
    );
    s.push_str("<rect width=\"760\" height=\"400\" rx=\"24\" fill=\"#1c0714\"/>\n");
    s.push_str("<text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#fce7f3\">ARA 173 · Atendimento Humanizado</text>\n");
    s.push_str("<text x=\"36\" y=\"80\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#f9a8d4\">nota das respostas da demo, na ordem da fila (0–100)</text>\n");
    let mut barras: Vec<(String, i64)> = r
        .casos
        .iter()
        .map(|a| (format!("cliente {}", a.emocao), a.nota))
        .collect();
    barras.push(("nota média".to_string(), r.nota_media));
    for (i, (rotulo, valor)) in barras.iter().enumerate() {
        let y = 112 + i as i64 * 54;
        let cor = if i + 1 == barras.len() { "#fbcfe8" } else { "#ec4899" };
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#fbcfe8\">{rotulo}</text>\n",
            y + 20
        ));
        s.push_str(&format!(
            "<rect x=\"260\" y=\"{y}\" width=\"400\" height=\"26\" rx=\"13\" fill=\"#3b1027\"/>\n"
        ));
        s.push_str(&format!(
            "<rect x=\"260\" y=\"{y}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"{cor}\"/>\n",
            valor * 4
        ));
        s.push_str(&format!(
            "<text x=\"676\" y=\"{}\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\" fill=\"#fdf2f8\">{valor}</text>\n",
            y + 21
        ));
    }
    s.push_str("</svg>\n");
    s
}
