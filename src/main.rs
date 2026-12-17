use ara1131::grafico::chart_svg;
use ara1131::json::parse_stations;
use ara1131::nucleo::{assess, demo_stations, summary_json, Summary};
use ara1131::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1131 — Guia de Postura (demo, 2026-12-17)",
        "es" => "ARA 1131 — Guía de Postura (demo, 2026-12-17)",
        _ => "ARA 1131 — Posture Guide (demo, 2026-12-17)",
    };
    let note = match lang {
        "pt" => "Orientação geral em linguagem simples — não é aconselhamento médico nem avaliação ergonômica profissional. Dor persistente: procure um profissional de saúde.",
        "es" => "Orientación general en lenguaje simple — no es consejo médico ni evaluación ergonómica profesional. Dolor persistente: consulta a un profesional de salud.",
        _ => "General guidance in simple language — not medical advice and not a professional ergonomic assessment. Persistent pain: see a health professional.",
    };
    println!("{}", title);
    for a in &s.ranking {
        println!("- {:<28} overall {:>5.1} {}", a.name, a.overall, a.level);
        for it in &a.items {
            println!(
                "    {:<16} {:>5.1} {:<8} {}",
                it.key, it.score, it.severity, it.advice
            );
        }
        if a.adjustments.is_empty() {
            println!("    adjustments: none urgent");
        } else {
            let list: Vec<String> = a
                .adjustments
                .iter()
                .map(|it| format!("{} ({:.1}, {})", it.advice, it.score, it.severity))
                .collect();
            println!("    adjustments first: {}", list.join(" -> "));
        }
    }
    println!(
        "{} stations · mean overall {:.1} · {} need attention · worst {}",
        s.count, s.mean_overall, s.needs_attention, s.worst
    );
    println!("{}", note);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11310").expect("bind 127.0.0.1:11310");
    println!("ARA 1131 Posture Guide at http://127.0.0.1:11310");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1131\",\"porta\":11310}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_stations()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/assess") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_stations(body).and_then(|r| assess(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1131 1.0.0"),
        "demo" => show(&assess(&demo_stations()).unwrap(), lang),
        "assess" | "avaliar" => {
            let path = args.get(1).expect("usage: ara1131 assess exemplo/estacao.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let stations = parse_stations(&raw).expect("parse stations");
            show(&assess(&stations).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_stations())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
