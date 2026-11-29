//! Lector del formato de texto KeyValues de Valve (`libraryfolders.vdf`, `appmanifest_*.acf`,
//! `localconfig.vdf`, `loginusers.vdf`). Solo lectura; las claves se comparan sin mayúsculas.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Mapa(Vec<(String, Valor)>),
}

impl Valor {
    /// Hijo por clave, sin distinguir mayúsculas.
    pub fn get(&self, k: &str) -> Option<&Valor> {
        match self {
            Valor::Mapa(v) => v
                .iter()
                .find(|(c, _)| c.eq_ignore_ascii_case(k))
                .map(|(_, v)| v),
            Valor::Texto(_) => None,
        }
    }
    /// Camino de claves.
    pub fn ruta(&self, ks: &[&str]) -> Option<&Valor> {
        ks.iter().try_fold(self, |v, k| v.get(k))
    }
    pub fn texto(&self, k: &str) -> Option<&str> {
        match self.get(k)? {
            Valor::Texto(s) => Some(s),
            Valor::Mapa(_) => None,
        }
    }
    pub fn numero(&self, k: &str) -> Option<u64> {
        self.texto(k)?.parse().ok()
    }
    pub fn hijos(&self) -> &[(String, Valor)] {
        match self {
            Valor::Mapa(v) => v,
            Valor::Texto(_) => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ErrorVdf(pub String);

impl std::fmt::Display for ErrorVdf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VDF inválido: {}", self.0)
    }
}

impl std::error::Error for ErrorVdf {}

/// Lee un documento: devuelve el mapa raíz (que suele tener una sola clave, como `"AppState"`).
pub fn parsear(s: &str) -> Result<Valor, ErrorVdf> {
    let tokens = tokens(s)?;
    let mut i = 0;
    let v = mapa(&tokens, &mut i, false)?;
    Ok(v)
}

#[derive(Debug, PartialEq)]
enum Tok {
    Cad(String),
    Abre,
    Cierra,
}

fn tokens(s: &str) -> Result<Vec<Tok>, ErrorVdf> {
    let mut v = Vec::new();
    let mut c = s.chars().peekable();
    while let Some(ch) = c.next() {
        match ch {
            '{' => v.push(Tok::Abre),
            '}' => v.push(Tok::Cierra),
            '"' => {
                let mut t = String::new();
                loop {
                    match c.next() {
                        Some('\\') => match c.next() {
                            Some('n') => t.push('\n'),
                            Some('t') => t.push('\t'),
                            Some(o) => t.push(o),
                            None => return Err(ErrorVdf("escape al final".into())),
                        },
                        Some('"') => break,
                        Some(o) => t.push(o),
                        None => return Err(ErrorVdf("comillas sin cerrar".into())),
                    }
                }
                v.push(Tok::Cad(t));
            }
            '/' if c.peek() == Some(&'/') => {
                for o in c.by_ref() {
                    if o == '\n' {
                        break;
                    }
                }
            }
            o if o.is_whitespace() => {}
            o => {
                // Claves sin comillas (aparecen en algunos archivos viejos).
                let mut t = String::from(o);
                while let Some(&n) = c.peek() {
                    if n.is_whitespace() || n == '{' || n == '}' || n == '"' {
                        break;
                    }
                    t.push(n);
                    c.next();
                }
                v.push(Tok::Cad(t));
            }
        }
    }
    Ok(v)
}

fn mapa(t: &[Tok], i: &mut usize, anidado: bool) -> Result<Valor, ErrorVdf> {
    let mut v = Vec::new();
    loop {
        match t.get(*i) {
            None if anidado => return Err(ErrorVdf("falta }".into())),
            None => return Ok(Valor::Mapa(v)),
            Some(Tok::Cierra) if anidado => {
                *i += 1;
                return Ok(Valor::Mapa(v));
            }
            Some(Tok::Cierra) => return Err(ErrorVdf("} de más".into())),
            Some(Tok::Abre) => return Err(ErrorVdf("{ sin clave".into())),
            Some(Tok::Cad(k)) => {
                *i += 1;
                let val = match t.get(*i) {
                    Some(Tok::Cad(s)) => {
                        *i += 1;
                        Valor::Texto(s.clone())
                    }
                    Some(Tok::Abre) => {
                        *i += 1;
                        mapa(t, i, true)?
                    }
                    _ => return Err(ErrorVdf(format!("la clave {k} no tiene valor"))),
                };
                v.push((k.clone(), val));
            }
        }
    }
}
