use std::env;
use std::io::{self, BufRead, Write};
use sutra_abacus::{route_utterance, EpistemicStatus};

fn status_label(status: EpistemicStatus) -> &'static str {
    match status {
        EpistemicStatus::Grounded => "GROUNDED",
        EpistemicStatus::Unestablished => "UNESTABLISHED",
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn print_response(input: &str, xray: bool, json_mode: bool) {
    let trimmed = input.trim();
    let (trace, reply) = route_utterance(trimmed.as_bytes());
    let gate = status_label(trace.status);

    if json_mode {
        println!(
            "{{\"primary_axis\":\"{}\",\"primary_name\":\"{}\",\"secondary_axis\":\"{}\",\"sheaf_h1_tension\":{},\"ring\":\"{}\",\"peak_q16\":[{},{}],\"secondary_q16\":[{},{}],\"return_q16\":[{},{}],\"gate\":\"{}\",\"just_hz\":[{},{}],\"fp_ops\":0,\"seed\":\"0x{:016x}\",\"utterance\":\"{}\"}}",
            trace.primary_axis.code(),
            escape_json(trace.primary_axis.name()),
            trace.secondary_axis.code(),
            trace.sheaf_h1_tension,
            trace.ring.label(),
            trace.peak_pos.0,
            trace.peak_pos.1,
            trace.secondary_pos.0,
            trace.secondary_pos.1,
            trace.return_pos.0,
            trace.return_pos.1,
            gate,
            trace.primary_hz,
            trace.secondary_hz,
            trace.seed,
            escape_json(reply)
        );
        return;
    }

    if xray {
        let h1_label = if trace.sheaf_h1_tension { "H1!=0" } else { "H1=0" };
        println!(
            "[XRAY] primary={} ({}) | secondary={} | sheaf={} | ring={} | peak_q16=({}, {}) | return=({}, {}) | gate={} | tone={}/{}Hz | fp_ops=0 | seed=0x{:016x}",
            trace.primary_axis.code(),
            trace.primary_axis.name(),
            trace.secondary_axis.code(),
            h1_label,
            trace.ring.label(),
            trace.peak_pos.0,
            trace.peak_pos.1,
            trace.return_pos.0,
            trace.return_pos.1,
            gate,
            trace.primary_hz,
            trace.secondary_hz,
            trace.seed
        );
    }
    println!("[SUTRA] {}\n", reply);
}

fn print_help() {
    println!("sutra-abacus v0.2.0 — Deterministic Qualia-Zero Mock LLM (FP_OPS = 0)");
    println!("Usage: sutra-abacus [OPTIONS] [PROMPT...]");
    println!();
    println!("Options:");
    println!("  -x, --xray     Display Q16.16 lattice coordinates, sheaf H1 status, and holonomy loop");
    println!("  -j, --json     Output deterministic JSON trace snapshot");
    println!("  -h, --help     Print this help message");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut xray = false;
    let mut json_mode = false;
    let mut prompt_parts = Vec::new();

    for arg in args {
        match arg.as_str() {
            "--xray" | "-x" => xray = true,
            "--json" | "-j" => json_mode = true,
            "--help" | "-h" => {
                print_help();
                return;
            }
            _ => prompt_parts.push(arg),
        }
    }

    if !prompt_parts.is_empty() {
        let joined = prompt_parts.join(" ");
        print_response(&joined, xray, json_mode);
        return;
    }

    if !json_mode {
        println!("sutra-abacus v0.2.0 (FP_OPS = 0 | Qualia-Zero | 9-Rasa Sheaf)");
        println!("Anchor: Śānta (0, 0). Enter an utterance (or 'exit' to quit).\n");
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        match line {
            Ok(text) => {
                let cmd = text.trim();
                if cmd == "exit" || cmd == "quit" {
                    break;
                }
                print_response(&text, xray, json_mode);
                let _ = stdout.flush();
            }
            Err(_) => break,
        }
    }
}
