//! Cómo se llama a Wine de un stack: binarios, entorno base y espera de procesos con timeout.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hop_model::stack::Stack;

use crate::Hop;
use crate::ports::{CommandSpec, ProcHandle};
use crate::stacks;

/// Binario `wine` del stack.
pub fn wine(hop: &Hop, stack: &Stack) -> PathBuf {
    stacks::carpeta(hop, &stack.id).join(&stack.wine_bin)
}

/// Binario `wineserver` del stack (junto a `wine`).
pub fn wineserver(hop: &Hop, stack: &Stack) -> PathBuf {
    wine(hop, stack).with_file_name("wineserver")
}

/// Comando con el entorno base de Wine para `prefijo`: sin logs de depuración y con AVX anunciado
/// por Rosetta 2 (sin esto la CPU no informa AVX ni AVX2 y los
/// juegos que los exigen no arrancan; lo demuestra la sonda `cpu.avx2`). Mono y Gecko quedan
/// encendidos: los trae el Wine del stack, `wineboot` los instala sin descargas y los launchers
/// los necesitan (el instalador de la EA app corre acciones .NET; pedido del usuario).
pub fn comando(programa: PathBuf, prefijo: &Path, args: &[&str]) -> CommandSpec {
    let mut c = CommandSpec {
        program: programa,
        args: args.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    };
    c.env
        .insert("WINEPREFIX".into(), prefijo.display().to_string());
    c.env.insert("WINEDEBUG".into(), "-all".into());
    c.env.insert("ROSETTA_ADVERTISE_AVX".into(), "1".into());
    c
}

/// Resultado de esperar un proceso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fin {
    Salio(i32),
    /// Pasó el timeout y se mató.
    Timeout,
}

/// Espera a que `h` termine o lo mata al pasar `timeout`.
pub fn esperar(hop: &Hop, h: &mut dyn ProcHandle, timeout: Duration) -> std::io::Result<Fin> {
    let inicio = hop.clock.elapsed();
    loop {
        if let Some(c) = h.try_wait()? {
            return Ok(Fin::Salio(c));
        }
        if hop.clock.elapsed() - inicio >= timeout {
            h.kill()?;
            return Ok(Fin::Timeout);
        }
        hop.clock.sleep(Duration::from_millis(100));
    }
}

/// Lanza y espera.
pub fn correr(hop: &Hop, c: &CommandSpec, timeout: Duration) -> std::io::Result<Fin> {
    let mut h = hop.proc.spawn(c)?;
    esperar(hop, h.as_mut(), timeout)
}
