//! `hop-telemetry [--direccion 127.0.0.1:8787] [--db telemetria.db]`.

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let valor = |k: &str, d: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1).cloned())
            .unwrap_or_else(|| d.to_string())
    };
    let direccion = valor("--direccion", "127.0.0.1:8787");
    let db = valor("--db", "telemetria.db");
    let l = std::net::TcpListener::bind(&direccion)?;
    eprintln!("hop-telemetry en http://{direccion} (base {db})");
    hop_telemetry::servir(l, std::path::Path::new(&db))?;
    Ok(())
}
