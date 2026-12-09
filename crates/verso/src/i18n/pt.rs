//! European Portuguese (`pt-PT`) interface translations.
//!
//! Static UI strings are matched via binary search on a sorted slice (or linear
//! lookup on small groups) — fast, allocation-free for exact hits, and safe
//! against colliding with book titles or author names. Dynamic strings are
//! handled by narrow, exact prefix/suffix patterns.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Translates an English UI string into European Portuguese (`pt-PT`),
/// returning `text` unchanged if it does not match any known UI string.
pub(super) fn translate(text: &str) -> Cow<'_, str> {
    if text.is_empty() {
        return Cow::Borrowed(text);
    }
    if let Some(&pt) = exact_map().get(text) {
        return Cow::Borrowed(pt);
    }
    if let Some(pt) = translate_dynamic(text) {
        return Cow::Owned(pt);
    }
    Cow::Borrowed(text)
}

fn exact_map() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| EXACT.iter().copied().collect())
}

fn translate_dynamic(text: &str) -> Option<String> {
    // Multi-line Book details card: "<title>\n\nAuthor: ...\n\nLanguage: ...\n\nStatus: ...\n\nFile: ..."
    if text.contains("\n\nAuthor: ") && text.contains("\n\nFile: ") {
        let mut out = text.replace("\n\nAuthor: ", "\n\nAutor: ");
        out = out.replace("\n\nSeries: ", "\n\nSérie: ");
        out = out.replace("\n\nLanguage: ", "\n\nIdioma: ");
        out = out.replace("\n\nStatus: ", "\n\nEstado: ");
        out = out.replace("\n\nFile: ", "\n\nFicheiro: ");
        for (en, pt) in [
            ("Estado: Reading", "Estado: A ler"),
            ("Estado: Unread", "Estado: Por ler"),
            ("Estado: Finished", "Estado: Terminado"),
            ("Estado: Did not finish", "Estado: Abandonado"),
            ("Autor: Unknown author", "Autor: Autor desconhecido"),
            ("Idioma: Unknown", "Idioma: Desconhecido"),
        ] {
            out = out.replace(en, pt);
        }
        return Some(out);
    }

    // Settings breadcrumb paths ("Display › Interface › Dark mode")
    if text.contains(" › ") {
        let mut changed = false;
        let parts: Vec<String> = text
            .split(" › ")
            .map(|p| {
                let t = translate(p);
                if t.as_ref() != p {
                    changed = true;
                }
                t.into_owned()
            })
            .collect();
        if changed {
            return Some(parts.join(" › "));
        }
    }

    // Middle-dot composite strings ("85% · Charging", "Display · dark mode", "Chapter 1 · 2 pages left")
    if text.contains(" · ") {
        let mut changed = false;
        let parts: Vec<String> = text
            .split(" · ")
            .map(|p| {
                let t = translate_dot_part(p);
                if t.as_ref() != p {
                    changed = true;
                }
                t.into_owned()
            })
            .collect();
        if changed {
            return Some(parts.join(" · "));
        }
    }

    // Leading-space fragments used in status lines
    if let Some(rest) = text.strip_prefix(" · ") {
        let t = translate_dot_part(rest);
        if t.as_ref() != rest {
            return Some(format!(" · {t}"));
        }
    }

    // Untested device notice
    if let Some(rest) = text.strip_prefix("Verso hasn’t been tested on ")
        && let Some(model) =
            rest.strip_suffix(" yet. If something looks wrong, Settings → Help → Create problem report.")
    {
        return Some(format!(
            "O Verso ainda não foi testado em {model}. Se algo parecer errado, vá a Definições → Ajuda → Criar relatório."
        ));
    }

    // Pagination & page indicators
    if let Some(rest) = text.strip_prefix("Page ")
        && let Some((a, b)) = rest.split_once(" of ")
        && is_num(a)
        && is_num(b)
    {
        return Some(format!("Página {a} de {b}"));
    }
    if let Some((a, b)) = text.split_once(" of ")
        && is_num(a)
        && (is_num(b) || b == "…")
    {
        return Some(format!("{a} de {b}"));
    }
    if let Some(n) = text.strip_prefix("Back to p. ") {
        return Some(format!("Voltar à p. {n}"));
    }
    if let Some(n) = text.strip_prefix("Return to page ") {
        return Some(format!("Voltar à página {n}"));
    }
    if let Some(n) = text.strip_prefix("Book ")
        && is_num(n)
    {
        return Some(format!("Livro {n}"));
    }

    // Reader bar time/pages left
    if let Some(n) = text.strip_suffix(" pages left")
        && is_num(n)
    {
        return Some(format!("Faltam {n} páginas"));
    }
    if text == "1 page left" {
        return Some("Falta 1 página".into());
    }
    if let Some(time) = text.strip_suffix(" left in chapter") {
        return Some(format!("{time} restantes no capítulo"));
    }
    if let Some(time) = text.strip_suffix(" left in book") {
        return Some(format!("{time} restantes no livro"));
    }
    if let Some(time) = text.strip_suffix(" min left")
        && is_num(time.strip_prefix('~').unwrap_or(time))
    {
        return Some(format!("faltam {time} min"));
    }
    if let Some(time) = text.strip_suffix(" left")
        && time.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '<' || c == '~')
        && (time.ends_with('m') || time.ends_with('h'))
    {
        return Some(format!("faltam {time}"));
    }
    if let Some(rest) = text.strip_prefix("page ")
        && !rest.is_empty()
    {
        return Some(format!("página {rest}"));
    }
    if let Some(rest) = text.strip_prefix("p. ")
        && let Some((screen, book)) = rest.split_once(" (book ")
        && let Some(label) = book.strip_suffix(')')
    {
        return Some(format!("p. {screen} (livro {label})"));
    }
    if let Some(rest) = text.strip_prefix("Another device: ") {
        return Some(format!("Outro dispositivo: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("re-reading ") {
        return Some(format!("a reler {rest}"));
    }

    // Counted nouns
    if let Some((n, unit)) = text.split_once(' ')
        && is_num(n)
    {
        let single = n == "1";
        let pt_unit = match unit {
            "book" => Some("livro"),
            "books" => Some("livros"),
            "folder" => Some("pasta"),
            "folders" => Some("pastas"),
            "author" => Some("autor"),
            "authors" => Some("autores"),
            "series" => Some(if single { "série" } else { "séries" }),
            "genre" => Some("género"),
            "genres" => Some("géneros"),
            "group" => Some("grupo"),
            "groups" => Some("grupos"),
            "tile" => Some("atalho"),
            "tiles" => Some("atalhos"),
            "page" => Some("página"),
            "pages" => Some("páginas"),
            "day" => Some("dia"),
            "days" => Some("dias"),
            "session" => Some("sessão"),
            "sessions" => Some("sessões"),
            "dictionary" => Some("dicionário"),
            "dictionaries" => Some("dicionários"),
            "match" => Some("resultado"),
            "matches" => Some("resultados"),
            "selected" => Some(if single { "selecionado" } else { "selecionados" }),
            "finished" => Some(if single { "terminado" } else { "terminados" }),
            "found" => Some(if single { "encontrado" } else { "encontrados" }),
            "skipped" => Some(if single { "ignorado" } else { "ignorados" }),
            "characters" => Some("caracteres"),
            "picture ready" => Some("imagem pronta"),
            "pictures ready" => Some("imagens prontas"),
            "needs attention" => Some("precisa de atenção"),
            "need attention" => Some("precisam de atenção"),
            "wpm" => Some("ppm"),
            _ => None,
        };
        if let Some(u) = pt_unit {
            return Some(format!("{n} {u}"));
        }
    }
    if let Some(n) = text.strip_suffix("\nselected")
        && is_num(n)
    {
        return Some(format!("{n}\nselecionados"));
    }

    // OPDS & Downloads
    if let Some(rest) = text.strip_prefix("Books by ") {
        return Some(format!("Livros de {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Books in the ")
        && let Some(series) = rest.strip_suffix(" series")
    {
        return Some(format!("Livros da série {series}"));
    }
    if let Some(rest) = text.strip_prefix("Downloading ") {
        return Some(format!("A transferir {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Downloaded ") {
        return Some(format!("Transferido: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Download failed: ") {
        return Some(format!("Falha na transferência: {}", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Download (")
        && let Some(inner) = rest.strip_suffix(')')
    {
        return Some(format!("Transferir ({inner})"));
    }
    if let Some(rest) = text.strip_prefix("Format: ") {
        return Some(format!("Formato: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Settings file: ") {
        return Some(format!("Ficheiro de definições: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Couldn’t read the OPDS feed: ") {
        return Some(format!("Não foi possível ler o catálogo OPDS: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Couldn’t save the book: ") {
        return Some(format!("Não foi possível guardar o livro: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Invalid catalog URL: ") {
        return Some(format!("URL do catálogo inválido: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Network error: ") {
        return Some(format!("Erro de rede: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("The OPDS server returned an error (HTTP ")
        && let Some(code) = rest.strip_suffix(").")
    {
        return Some(format!("O servidor OPDS devolveu um erro (HTTP {code})."));
    }

    // Reading stats & progress
    if let Some(rest) = text.strip_suffix(" today") {
        return Some(format!("{rest} hoje"));
    }
    if let Some(rest) = text.strip_suffix(" this week") {
        return Some(format!("{rest} esta semana"));
    }
    if let Some(rest) = text.strip_suffix(" read")
        && !rest.is_empty()
        && rest.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '<')
    {
        return Some(format!("{rest} lidos"));
    }
    if let Some(rest) = text.strip_prefix("First read: ") {
        return Some(format!("Primeira leitura: {}", translate_date_words(rest)));
    }
    if let Some(rest) = text.strip_prefix("Finished: ") {
        return Some(format!("Terminado: {}", translate_date_words(rest)));
    }
    if let Some(rest) = text.strip_prefix("Finished ") {
        return Some(format!("Terminado em {}", translate_date_words(rest)));
    }
    if let Some(rest) = text.strip_prefix("Days read: ") {
        return Some(format!("Dias lidos: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Pages read: ") {
        return Some(format!("Páginas lidas: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Time read: ") {
        return Some(format!("Tempo lido: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Reading pace: ")
        && let Some(pace) = rest.strip_suffix(" words/min")
    {
        return Some(format!("Ritmo de leitura: {pace} palavras/min"));
    }
    if let Some(rest) = text.strip_prefix("Today: ") {
        return Some(format!("Hoje: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Goal: ") {
        return Some(format!("Meta: {rest}"));
    }
    if let Some(rest) = text.strip_suffix(" goal") {
        return Some(format!("meta {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Reading sessions (")
        && let Some(inner) = rest.strip_suffix(')')
    {
        return Some(format!("Sessões de leitura ({inner})"));
    }
    if let Some(rest) = text.strip_prefix("Read in ") {
        if let Some((time, days)) = rest.split_once(" across ")
            && let Some(d) = days.strip_suffix(" days")
        {
            return Some(format!("Lido em {time} ao longo de {d} dias"));
        }
        return Some(format!("Lido em {rest}"));
    }

    // Reader & search
    if let Some(rest) = text.strip_prefix("Searching… ") {
        return Some(format!("A procurar… {rest}"));
    }
    if let Some(rest) = text.strip_prefix("No matches for “")
        && let Some(q) = rest.strip_suffix('”')
    {
        return Some(format!("Sem resultados para “{q}”"));
    }
    if let Some(rest) = text.strip_prefix("First ")
        && let Some(n) = rest.strip_suffix(" matches")
    {
        return Some(format!("Primeiros {n} resultados"));
    }
    if let Some(rest) = text.strip_suffix(" so far") {
        return Some(format!("{} até agora", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Next: ") {
        return Some(format!("Seguinte: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Note: ") {
        return Some(format!("Nota: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Note ")
        && !rest.is_empty()
    {
        return Some(format!("Nota {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Exported to ") {
        return Some(format!("Exportado para {rest}"));
    }
    if let Some(rest) = text.strip_prefix("A note can hold up to ")
        && let Some(n) = rest.strip_suffix(" characters.")
    {
        return Some(format!("Uma nota pode ter até {n} caracteres."));
    }

    // Dictionary & translation
    if let Some(rest) = text.strip_prefix("Set: ")
        && let Some(name) = rest.strip_suffix(" · Change")
    {
        return Some(format!("Conjunto: {name} · Alterar"));
    }
    if let Some(rest) = text.strip_prefix("Auto (")
        && let Some(inner) = rest.strip_suffix(')')
    {
        return Some(format!("Automático ({inner})"));
    }
    if let Some(rest) = text.strip_prefix("Searching ")
        && let Some(lang) = rest.strip_suffix(" Wikipedia…")
    {
        return Some(format!("A procurar na Wikipédia ({lang})…"));
    }
    if let Some(rest) = text.strip_prefix("Opening “")
        && let Some(name) = rest.strip_suffix("”…")
    {
        return Some(format!("A abrir “{name}”…"));
    }
    if let Some(rest) = text.strip_prefix("Redirected from “")
        && let Some(name) = rest.strip_suffix('”')
    {
        return Some(format!("Redirecionado de “{name}”"));
    }
    if let Some(rest) = text.strip_prefix("Base form of “")
        && let Some(word) = rest.strip_suffix('”')
    {
        return Some(format!("Forma base de “{word}”"));
    }
    if let Some(rest) = text.strip_prefix("Base forms of “")
        && let Some(word) = rest.strip_suffix('”')
    {
        return Some(format!("Formas base de “{word}”"));
    }
    if let Some(rest) = text.strip_suffix(" (base form)") {
        return Some(format!("{rest} (forma base)"));
    }
    if let Some(rest) = text.strip_prefix("This is already ") {
        return Some(format!("Já está em {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Translate: ") {
        return Some(format!("Traduzir: {}", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Languages: ") {
        return Some(format!("Idiomas: {rest}"));
    }

    // Library / folders / delete / move prompts
    if let Some(rest) = text.strip_prefix("Finding books in ")
        && let Some(path) = rest.strip_suffix('…')
    {
        return Some(format!("A procurar livros em {path}…"));
    }
    if let Some(rest) = text.strip_prefix("Deleted “")
        && let Some(name) = rest.strip_suffix('”')
    {
        return Some(format!("Eliminado: “{name}”"));
    }
    if let Some(rest) = text.strip_prefix("Deleting ")
        && let Some(name) = rest.strip_suffix('…')
    {
        return Some(format!("A eliminar {name}…"));
    }
    if let Some(rest) = text.strip_prefix("Deleted ") {
        return Some(format!("Eliminado: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Moving ") {
        return Some(format!("A mover {}", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Moved ")
        && let Some((a, b)) = rest.split_once(" of ")
    {
        return Some(format!("Movidos {a} de {b}"));
    }
    if let Some(rest) = text.strip_prefix("Added ") {
        return Some(format!("Adicionado: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Removed ") {
        return Some(format!("Removido: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Library now uses ") {
        return Some(format!("A biblioteca usa agora {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Up to ") {
        if let Some(when) = rest.strip_prefix("date. Checked ").and_then(|r| r.strip_suffix('.')) {
            return Some(format!("Atualizado. Verificado {}.", translate(when)));
        }
        if let Some(n) = rest.strip_suffix(" books can be pinned. Unpin one first.") {
            return Some(format!("Pode fixar até {n} livros. Desafixe um primeiro."));
        }
        return Some(format!("Até {rest}"));
    }
    if let Some(rest) = text.strip_prefix("A folder named “")
        && let Some(name) = rest.strip_suffix("” already exists here.")
    {
        return Some(format!("Já existe uma pasta chamada “{name}” aqui."));
    }
    if let Some(rest) = text.strip_prefix("“") {
        if let Some(title) = rest.strip_suffix("” and its reading progress will be removed from this device.") {
            return Some(format!("“{title}” e o seu progresso de leitura serão removidos deste dispositivo."));
        }
        if let Some(name) = rest.strip_suffix("” already exists here.") {
            return Some(format!("“{name}” já existe aqui."));
        }
    }
    if let Some(rest) = text.strip_prefix("The empty folder “")
        && let Some(name) = rest.strip_suffix("” will be removed from this device.")
    {
        return Some(format!("A pasta vazia “{name}” será removida deste dispositivo."));
    }

    // Settings summaries & dynamic values
    if let Some(rest) = text.strip_prefix("Installed: Verso ") {
        return Some(format!("Instalado: Verso {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Verso ") {
        if let Some(v) = rest.strip_suffix(" is available") {
            return Some(format!("Verso {v} disponível"));
        }
        if let Some((v, tail)) = rest.split_once(" is available, a ")
            && let Some((size, after)) = tail.split_once(" download.")
        {
            let mut out = format!("Verso {v} disponível (transferência de {size}).");
            let mut rem = after;
            if let Some(r) = rem.strip_prefix(" You skipped it.") {
                out.push_str(" Ignorou esta versão.");
                rem = r;
            }
            if let Some(when) = rem.strip_prefix(" Checked ").and_then(|r| r.strip_suffix('.')) {
                out.push_str(&format!(" Verificado {}.", translate(when)));
            }
            return Some(out);
        }
        if let Some(v) = rest.strip_suffix(" came out in the meantime. Update again to get it.") {
            return Some(format!("Entretanto saiu o Verso {v}. Atualize novamente para o obter."));
        }
    }
    if let Some(rest) = text.strip_prefix("Tried ")
        && let Some((when, rest)) = rest.split_once(": ")
    {
        let (err, checked) = match rest.split_once(" Last checked ") {
            Some((e, c)) => (e, c.strip_suffix('.')),
            None => (rest, None),
        };
        let mut out = format!("Tentativa ({}): {}", translate(when), translate(err));
        if let Some(c) = checked {
            out.push_str(&format!(" Última verificação: {}.", translate(c)));
        }
        return Some(out);
    }
    if let Some(rest) = text.strip_prefix("The update server had a problem (error ")
        && let Some(code) = rest.strip_suffix(").")
    {
        return Some(format!("O servidor de atualizações teve um problema (erro {code})."));
    }
    if let Some(rest) = text.strip_prefix("Downloading… ")
        && let Some((done, total)) = rest.split_once(" of ")
    {
        return Some(format!("A transferir… {done} de {total}"));
    }
    if let Some(v) = text.strip_prefix("Update to ") {
        return Some(format!("Atualizar para {v}"));
    }
    if let Some(rest) = text.strip_prefix("Nothing was changed: Verso ")
        && let Some(v) = rest.strip_suffix(" is still installed.")
    {
        return Some(format!("Nada foi alterado: o Verso {v} continua instalado."));
    }
    if let Some(rest) = text.strip_prefix("Verso restarts with version ")
        && let Some((prev, cur)) = rest.split_once(" and won’t offer ").and_then(|(p, r)| {
            r.strip_suffix(" again. Your books, settings and reading positions stay as they are.").map(|c| (p, c))
        })
    {
        return Some(format!(
            "O Verso reinicia com a versão {prev} e não volta a oferecer a {cur}. Os seus livros e definições mantêm-se."
        ));
    }
    if let Some(v) = text.strip_prefix("Updated to Verso ") {
        return Some(format!("Atualizado para Verso {v}"));
    }
    if let Some(v) = text.strip_prefix("From Verso ") {
        return Some(format!("A partir do Verso {v}"));
    }
    if let Some(v) = text.strip_prefix("Back to Verso ") {
        return Some(format!("De volta ao Verso {v}"));
    }
    if let Some((size, date)) = text.split_once(" download\nReleased ") {
        return Some(format!("Transferência de {size}\nLançado em {}", translate_date_words(date)));
    }
    if let Some(rest) = text.strip_prefix("The battery is at ")
        && let Some((pct, min)) = rest
            .split_once("%. Charge it to ")
            .and_then(|(p, r)| r.strip_suffix("% or plug in a charger to update.").map(|m| (p, m)))
    {
        return Some(format!("A bateria está a {pct}%. Carregue até {min}% ou ligue o carregador para atualizar."));
    }
    if let Some(rest) = text.strip_prefix("The update needs ")
        && let Some(size) = rest.strip_suffix(" more space on the Kindle. Remove some books and try again.")
    {
        return Some(format!(
            "A atualização precisa de mais {size} livres no Kindle. Remova alguns livros e tente novamente."
        ));
    }
    if let Some(rest) = text.strip_suffix(" not found, using Inter") {
        return Some(format!("{rest} não encontrado, a usar Inter"));
    }
    if let Some(rest) = text.strip_prefix("Over ")
        && let Some(kb) = rest.strip_suffix(" KB")
    {
        return Some(format!("Mais de {kb} KB"));
    }
    if let Some(rest) = text.strip_suffix(" download") {
        return Some(format!("transferência de {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Every ")
        && let Some(h) = rest.strip_suffix(" hours, at start or wake with Wi-Fi on.")
    {
        return Some(format!("A cada {h} horas, ao iniciar ou acordar com Wi-Fi ligado."));
    }
    if let Some(rest) = text.strip_prefix("Every ")
        && let Some(h) = rest.strip_suffix(" hours, only when Wi-Fi is already on.")
    {
        return Some(format!("A cada {h} horas, apenas quando o Wi-Fi já está ligado."));
    }
    if let Some(rest) = text.strip_prefix("full refresh every ")
        && let Some(n) = rest.strip_suffix(" pages")
    {
        return Some(format!("atualização completa a cada {n} páginas"));
    }
    if let Some(rest) = text.strip_prefix("Port ")
        && let Some(port) = rest.strip_suffix(", key login only")
    {
        return Some(format!("Porta {port}, apenas chave SSH"));
    }
    if let Some(rest) = text.strip_prefix("or ")
        && rest.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return Some(format!("ou {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Report saved: ") {
        return Some(format!("Relatório guardado: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Couldn't save ") {
        return Some(format!("Não foi possível guardar {}", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Couldn’t save ") {
        return Some(format!("Não foi possível guardar {}", translate(rest)));
    }
    if let Some(rest) = text.strip_prefix("Go back to ") {
        return Some(format!("Voltar para {rest}"));
    }
    if let Some(rest) = text.strip_prefix("What’s new in Verso ") {
        return Some(format!("Novidades no Verso {rest}"));
    }
    if let Some(rest) = text.strip_suffix(" tap zones") {
        return Some(format!("zonas de toque: {}", translate(rest)));
    }
    if let Some(rest) = text.strip_suffix(" text shaping") {
        return Some(format!("formatação: {}", translate(rest)));
    }
    if let Some(rest) = text.strip_suffix(" storage") {
        return Some(format!("Armazenamento {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Dictionary: ") {
        return Some(format!("Dicionário: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("Starts with ") {
        return Some(format!("Começa por {rest}"));
    }
    if let Some(rest) = text.strip_prefix("It’s inside ")
        && let Some(folder) = rest.strip_suffix(", which is chosen")
    {
        return Some(format!("Está dentro de {folder}, que está selecionada"));
    }

    // Progress sync status, errors & relative ages
    if let Some(n) = text.strip_suffix(" min ago")
        && is_num(n)
    {
        return Some(format!("há {n} min"));
    }
    if let Some(n) = text.strip_suffix(" hours ago")
        && is_num(n)
    {
        return Some(format!("há {n} horas"));
    }
    if let Some(n) = text.strip_suffix(" days ago")
        && is_num(n)
    {
        return Some(format!("há {n} dias"));
    }
    if let Some(rest) = text.strip_prefix("every ")
        && let Some(m) = rest.strip_suffix(" min")
        && is_num(m)
    {
        return Some(format!("a cada {m} min"));
    }
    if let Some(rest) = text.strip_prefix("Synced ")
        && let Some(when) = rest.strip_suffix('.')
    {
        return Some(format!("Sincronizado {}.", translate(when)));
    }
    if let Some((msg, rest)) = text.split_once(". Tried ")
        && let Some(when) = rest.strip_suffix('.')
    {
        return Some(format!("{}. Tentativa: {}.", translate(msg), translate(when)));
    }
    if let Some(rest) = text.strip_prefix("Couldn't reach the server: ") {
        return Some(format!("Não foi possível contactar o servidor: {rest}"));
    }
    if let Some(rest) = text.strip_prefix("The server answered ") {
        if let Some(code) = rest.strip_suffix('.')
            && is_num(code)
        {
            return Some(format!("O servidor respondeu {code}."));
        }
        if is_num(rest) {
            return Some(format!("O servidor respondeu {rest}"));
        }
    }

    // Dates containing English month/weekday names (e.g. "5 December 2026", "Mon, 5 December")
    let date_pt = translate_date_words(text);
    if date_pt != text {
        return Some(date_pt);
    }

    None
}

fn translate_dot_part(part: &str) -> Cow<'_, str> {
    if part == "Charging" {
        return Cow::Borrowed("A carregar");
    }
    if part == "Change" {
        return Cow::Borrowed("Alterar");
    }
    if part == "Goal met" {
        return Cow::Borrowed("Meta atingida");
    }
    if part == "Skipped" {
        return Cow::Borrowed("Ignorado");
    }
    if part == "dark mode" {
        return Cow::Borrowed("modo escuro");
    }
    if part == "rest left in place" {
        return Cow::Borrowed("restantes mantidos");
    }
    if part == "Long-press for details." {
        return Cow::Borrowed("Prima sem soltar para detalhes.");
    }
    if let Some(rest) = part.strip_prefix("Checked ") {
        return Cow::Owned(format!("Verificado: {}", translate(rest)));
    }
    if let Some(rest) = part.strip_prefix("released ") {
        return Cow::Owned(format!("lançado em {}", translate_date_words(rest)));
    }
    translate(part)
}

fn translate_date_words(text: &str) -> String {
    // Only touch strings that look like calendar dates (contain a digit or comma + English month/weekday)
    let has_digit = text.chars().any(|c| c.is_ascii_digit());
    let has_comma = text.contains(", ");
    if !has_digit && !has_comma {
        return text.to_owned();
    }
    let mut out = text.to_owned();
    for (en, pt) in [
        ("January", "janeiro"),
        ("February", "fevereiro"),
        ("March", "março"),
        ("April", "abril"),
        ("May", "maio"),
        ("June", "junho"),
        ("July", "julho"),
        ("August", "agosto"),
        ("September", "setembro"),
        ("October", "outubro"),
        ("November", "novembro"),
        ("December", "dezembro"),
        ("Mon, ", "Seg, "),
        ("Tue, ", "Ter, "),
        ("Wed, ", "Qua, "),
        ("Thu, ", "Qui, "),
        ("Fri, ", "Sex, "),
        ("Sat, ", "Sáb, "),
        ("Sun, ", "Dom, "),
    ] {
        if out.contains(en) {
            out = out.replace(en, pt);
        }
    }
    out
}

fn is_num(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '+')
}

/// Exact English -> European Portuguese (`pt-PT`) UI string table.
const EXACT: &[(&str, &str)] = &[
    // Common buttons & navigation
    ("OK", "OK"),
    ("Cancel", "Cancelar"),
    ("Close", "Fechar"),
    ("Back", "Voltar"),
    ("Next", "Seguinte"),
    ("Previous", "Anterior"),
    ("Done", "Concluído"),
    ("Save", "Guardar"),
    ("Saved", "Guardado"),
    ("Delete", "Eliminar"),
    ("Delete…", "Eliminar…"),
    ("Remove", "Remover"),
    ("Rename", "Mudar nome"),
    ("Rename…", "Mudar nome…"),
    ("Create", "Criar"),
    ("Open", "Abrir"),
    ("Apply to all", "Aplicar a todos"),
    ("Keep both", "Manter ambos"),
    ("Skip", "Ignorar"),
    ("Try again", "Tentar novamente"),
    ("Retry", "Tentar novamente"),
    ("Retry saving", "Tentar guardar"),
    ("Stop", "Parar"),
    ("Start", "Iniciar"),
    ("Start again", "Iniciar novamente"),
    ("Later", "Mais tarde"),
    ("Continue", "Continuar"),
    ("Reset", "Repor"),
    ("Reset to default", "Repor predefinições"),
    ("Undo", "Anular"),
    ("Return", "Voltar"),
    ("Stay here", "Ficar aqui"),
    ("Go there", "Ir para lá"),
    ("Enable", "Ativar"),
    ("Disable", "Desativar"),
    ("Install", "Instalar"),
    ("Installed", "Instalado"),
    ("Update", "Atualizar"),
    ("Download", "Transferir"),
    ("Download again", "Transferir novamente"),
    ("Downloaded", "Transferido"),
    ("Details", "Detalhes"),
    ("Search", "Procurar"),
    ("Select", "Selecionar"),
    ("Select all", "Selecionar tudo"),
    ("Move", "Mover"),
    ("Paste", "Colar"),
    ("Export", "Exportar"),
    ("Import", "Importar"),
    ("Refresh", "Atualizar"),
    ("Rescan", "Reanalisar"),
    ("Clear", "Limpar"),
    ("On", "Ligado"),
    ("Off", "Desligado"),
    ("Auto", "Auto"),
    ("All", "Tudo"),
    ("None", "Nenhum"),
    ("Nothing", "Nada"),
    ("Unknown", "Desconhecido"),
    ("Untitled", "Sem título"),
    ("Default", "Predefinido"),
    ("Custom", "Personalizado"),
    ("Waiting", "Em espera"),
    ("Failed", "Falhou"),
    ("Empty", "Vazio"),
    ("Checking…", "A verificar…"),
    ("Loading…", "A carregar…"),
    ("Preparing…", "A preparar…"),
    ("Starting…", "A iniciar…"),
    ("Stopping…", "A parar…"),
    ("Scanning…", "A analisar…"),
    ("Deleting…", "A eliminar…"),
    ("Downloading…", "A transferir…"),
    ("Installing…", "A instalar…"),
    ("Removing…", "A remover…"),
    ("Unpacking…", "A extrair…"),
    ("Cancelling…", "A cancelar…"),
    ("Restarting…", "A reiniciar…"),
    ("Exporting…", "A exportar…"),
    ("Turning on…", "A ligar…"),
    ("Turning off…", "A desligar…"),
    ("Connecting to Wi-Fi…", "A ligar ao Wi-Fi…"),
    ("Waiting for Wi-Fi…", "À espera de Wi-Fi…"),
    ("Waiting for Wi-Fi to connect…", "À espera de ligação Wi-Fi…"),
    ("Unavailable", "Indisponível"),
    // Home & Library
    ("Home", "Início"),
    ("HOME", "INÍCIO"),
    ("Library", "Biblioteca"),
    ("All books", "Todos os livros"),
    ("Books", "Livros"),
    ("Folders", "Pastas"),
    ("Authors", "Autores"),
    ("Series", "Séries"),
    ("Genres", "Géneros"),
    ("Status", "Estado"),
    ("Title", "Título"),
    ("Author", "Autor"),
    ("Recently read", "Lidos recentemente"),
    ("Recently added", "Adicionados recentemente"),
    ("Recent", "Recentes"),
    ("Recent books", "Livros recentes"),
    ("Continue reading", "Continuar a ler"),
    ("Continue reading only", "Apenas continuar a ler"),
    ("Start reading", "Começar a ler"),
    ("Reading", "Leitura"),
    ("Unread", "Por ler"),
    ("Finished", "Terminado"),
    ("Did not finish", "Abandonado"),
    ("DNF", "Aband."),
    ("New", "Novo"),
    ("List", "Lista"),
    ("Tiles", "Grelha"),
    ("View", "Vista"),
    ("Stats", "Estatísticas"),
    ("Reading stats", "Estatísticas de leitura"),
    ("Book details", "Detalhes do livro"),
    ("Folder details", "Detalhes da pasta"),
    ("Folder name", "Nome da pasta"),
    ("Folder path", "Caminho da pasta"),
    ("New folder", "Nova pasta"),
    ("New folder…", "Nova pasta…"),
    ("Rename folder", "Mudar nome da pasta"),
    ("Folder created", "Pasta criada"),
    ("Folder renamed", "Nome da pasta alterado"),
    ("Library updated", "Biblioteca atualizada"),
    ("Pin to Home", "Fixar no Início"),
    ("Pinned to Home", "Fixado no Início"),
    ("Unpin from Home", "Desafixar do Início"),
    ("Unpinned from Home", "Desafixado do Início"),
    ("Remove from Home", "Remover do Início"),
    ("Removed from Home", "Removido do Início"),
    ("Mark finished", "Marcar terminado"),
    ("Mark unfinished", "Marcar por terminar"),
    ("Mark did not finish", "Marcar abandonado"),
    ("Mark all finished", "Marcar todos terminados"),
    ("Mark all unfinished", "Marcar todos por terminar"),
    ("Mark all finished?", "Marcar todos como terminados?"),
    ("Mark all unfinished?", "Marcar todos por terminar?"),
    ("Mark folder finished?", "Marcar pasta como terminada?"),
    ("Mark folder unfinished?", "Marcar pasta por terminar?"),
    ("Marked finished", "Marcado como terminado"),
    ("Marked unfinished", "Marcado por terminar"),
    ("Marked did not finish", "Marcado como abandonado"),
    ("Delete book?", "Eliminar livro?"),
    ("Delete folder?", "Eliminar pasta?"),
    ("Delete selection?", "Eliminar seleção?"),
    ("Book was removed", "O livro foi removido"),
    ("Deletion incomplete", "Eliminação incompleta"),
    ("Move incomplete", "Movimentação incompleta"),
    ("Name already taken", "Nome já existente"),
    ("Choose a destination folder", "Escolha uma pasta de destino"),
    ("Choose a different folder", "Escolha outra pasta"),
    ("Choose folders", "Escolher pastas"),
    ("Cannot paste inside a moving folder", "Não pode colar dentro da pasta movida"),
    ("Paste or cancel first", "Cole ou cancele primeiro"),
    ("The selection has changed", "A seleção mudou"),
    ("Go to page", "Ir para página"),
    ("Synopsis", "Sinopse"),
    ("This book has no synopsis", "Este livro não tem sinopse"),
    ("This book has no synopsis.", "Este livro não tem sinopse."),
    ("Unknown author", "Autor desconhecido"),
    ("This folder", "Esta pasta"),
    ("This folder is empty", "Esta pasta está vazia"),
    ("This author", "Este autor"),
    ("This genre", "Este género"),
    ("This group", "Este grupo"),
    ("This group is empty", "Este grupo está vazio"),
    ("This series", "Esta série"),
    ("No books", "Sem livros"),
    ("No books.", "Sem livros."),
    (
        "No books yet. Verso reads EPUB, PDF, FB2, comic, Markdown and text files.",
        "Ainda sem livros. O Verso lê ficheiros EPUB, PDF, FB2, BD, Markdown e texto.",
    ),
    ("No books in a series.", "Sem livros numa série."),
    ("No books in this scope.", "Sem livros aqui."),
    (
        "No genres. They come from the books' own tags: EPUB subjects, calibre tags, Markdown tags.",
        "Sem géneros. Vêm das etiquetas dos livros (EPUB, Calibre, Markdown).",
    ),
    (
        "No matching books. Try another title, author or filename.",
        "Nenhum livro encontrado. Tente outro título, autor ou ficheiro.",
    ),
    ("No reading yet", "Ainda sem leitura"),
    ("None this week", "Nada esta semana"),
    ("Open a book from Library to start reading", "Abra um livro na Biblioteca para começar a ler"),
    ("Finding books…", "A procurar livros…"),
    ("Finding your books…", "A procurar os seus livros…"),
    ("Loading reading states…", "A carregar progresso…"),
    ("Search in this folder", "Procurar nesta pasta"),
    ("Search in this group", "Procurar neste grupo"),
    ("Title, author, series or genre", "Título, autor, série ou género"),
    ("Send books over Wi-Fi", "Enviar livros por Wi-Fi"),
    ("Verso closed unexpectedly", "O Verso fechou inesperadamente"),
    ("Verso closed unexpectedly. A report was saved.", "O Verso fechou inesperadamente. Foi guardado um relatório."),
    (
        "Verso can't find your library folder. It may have been renamed, moved or deleted.",
        "O Verso não encontra a pasta da biblioteca. Pode ter sido movida ou eliminada.",
    ),
    ("Looking for books on this Kindle…", "A procurar livros neste Kindle…"),
    (
        "No books on this Kindle yet. Verso opens EPUB, PDF, FB2, TXT, comics and Markdown, but not Amazon’s AZW3, KFX or MOBI books. Send some over Wi-Fi from a computer or phone.",
        "Ainda não há livros neste Kindle. O Verso abre EPUB, PDF, FB2, TXT, BD e Markdown (não abre AZW3, KFX ou MOBI da Amazon). Envie livros por Wi-Fi ou USB.",
    ),
    ("Keep at least one folder", "Mantenha pelo menos uma pasta"),
    ("Add folder", "Adicionar pasta"),
    ("Add this folder", "Adicionar esta pasta"),
    ("Use this folder instead", "Usar esta pasta em vez disso"),
    ("No subfolders", "Sem subpastas"),
    ("This folder is already in your library.", "Esta pasta já está na sua biblioteca."),
    (
        "Books in this folder and its subfolders will appear in your library.",
        "Os livros nesta pasta e nas suas subpastas aparecerão na biblioteca.",
    ),
    ("Couldn’t open this folder.", "Não foi possível abrir esta pasta."),
    ("Couldn't save library folders", "Não foi possível guardar as pastas da biblioteca"),
    // Top Drawer
    ("Top Drawer", "Menu superior"),
    ("Light", "Luz"),
    ("Warmth", "Calor"),
    ("Wi-Fi", "Wi-Fi"),
    ("Wi-Fi is off", "Wi-Fi desligado"),
    ("Bluetooth", "Bluetooth"),
    ("Dark mode", "Modo escuro"),
    ("Orientation", "Orientação"),
    ("Rotation", "Rotação"),
    ("Portrait", "Vertical"),
    ("Portrait upside down", "Vertical invertido"),
    ("Landscape", "Horizontal"),
    ("Landscape left", "Horizontal esq."),
    ("Landscape upside down", "Horizontal invertido"),
    ("Upside down", "Invertido"),
    ("Flipped", "Invertido"),
    ("Locked", "Bloqueado"),
    ("Now", "Agora"),
    ("Clear screen", "Limpar ecrã"),
    ("Wi-Fi transfer", "Transferir Wi-Fi"),
    ("Transfer", "Transferir"),
    ("Books & files", "Livros e ficheiros"),
    ("Web app", "App web"),
    ("OPDS", "OPDS"),
    ("Catalog", "Catálogo"),
    ("OPDS catalog", "Catálogo OPDS"),
    ("Settings", "Definições"),
    ("All options", "Todas as opções"),
    ("Sleep", "Suspender"),
    ("Exit", "Sair"),
    ("To Kindle", "Para o Kindle"),
    ("Report", "Relatório"),
    ("Problem report", "Relatório"),
    ("Problems", "Problemas"),
    ("Animation", "Animação"),
    ("Page turn animation", "Animação de página"),
    ("Swap keys", "Trocar botões"),
    ("Swap page buttons", "Trocar botões de página"),
    ("SSH", "SSH"),
    // Reader & Reader Menu & Text Sheet & Page View
    ("Contents", "Índice"),
    ("Layout", "Esquema"),
    ("Notes", "Notas"),
    ("Note", "Nota"),
    ("Book", "Livro"),
    ("Opening book…", "A abrir livro…"),
    ("Laying out…", "A paginar…"),
    ("Loading contents…", "A carregar índice…"),
    ("This book has no table of contents", "Este livro não tem índice"),
    ("Text", "Texto"),
    ("Format", "Formato"),
    ("FONT", "TIPO DE LETRA"),
    ("Font", "Tipo de letra"),
    ("SIZE", "TAMANHO"),
    ("Size", "Tamanho"),
    ("WEIGHT", "ESPESSURA"),
    ("Weight", "Espessura"),
    ("CONTRAST", "CONTRASTE"),
    ("Contrast", "Contraste"),
    ("LINE SPACING", "ENTRELINHA"),
    ("Line spacing", "Entrelinha"),
    ("WORD SPACING", "ESPAÇO PALAVRAS"),
    ("Word spacing", "Espaço entre palavras"),
    ("ALIGNMENT", "ALINHAMENTO"),
    ("Justify", "Justificado"),
    ("Left", "Esquerda"),
    ("PARAGRAPHS", "PARÁGRAFOS"),
    ("Paragraphs", "Parágrafos"),
    ("Indent", "Avanço"),
    ("Spaced", "Espaçado"),
    ("Both", "Ambos"),
    ("Hyphenation", "Hifenização"),
    ("Book styles", "Estilos do livro"),
    ("Publisher font", "Letra da editora"),
    ("Inter (default)", "Inter (predefinido)"),
    ("Loading fonts…", "A carregar tipos de letra…"),
    ("More fonts…", "Mais tipos de letra…"),
    ("Page view", "Vista de página"),
    ("Page", "Página"),
    ("Width", "Largura"),
    ("Columns", "Colunas"),
    ("Crop margins", "Recortar margens"),
    ("Fit", "Ajustar"),
    ("Fill", "Preencher"),
    ("Page layout", "Esquema da página"),
    ("MARGINS", "MARGENS"),
    ("MARGINS (MM)", "MARGENS (MM)"),
    ("BARS", "BARRAS"),
    ("Top", "Topo"),
    ("Bottom", "Fundo"),
    ("Side", "Lateral"),
    ("Top bar", "Barra superior"),
    ("Bottom bar", "Barra inferior"),
    ("Top & bottom bars", "Barras superior e inferior"),
    ("Show bar", "Mostrar barra"),
    ("PROGRESS LINE", "LINHA DE PROGRESSO"),
    ("Progress line only", "Apenas linha de progresso"),
    ("Chapter marks", "Marcas de capítulo"),
    ("Tap a slot to change what it shows", "Toque num espaço para alterar o que mostra"),
    ("Chapter title", "Título do capítulo"),
    ("Chapter and pages left", "Capítulo e páginas restantes"),
    ("Book title", "Título do livro"),
    ("Pages left in chapter", "Páginas restantes no capítulo"),
    ("Page in chapter", "Página no capítulo"),
    ("Time left in chapter", "Tempo restante no capítulo"),
    ("Percent", "Percentagem"),
    ("Page / total", "Página / total"),
    ("Book page", "Página do livro"),
    ("Time left in book", "Tempo restante no livro"),
    ("Clock (24 h)", "Relógio (24 h)"),
    ("Clock (12 h)", "Relógio (12 h)"),
    ("Battery", "Bateria"),
    ("Bookmarks", "Marcadores"),
    ("Highlights", "Destaques"),
    ("Highlight", "Destacar"),
    ("Underline", "Sublinhar"),
    ("Strikethrough", "Riscar"),
    ("Yellow", "Amarelo"),
    ("Orange", "Laranja"),
    ("Blue", "Azul"),
    ("Pink", "Rosa"),
    ("Green", "Verde"),
    ("Add note", "Adicionar nota"),
    ("Edit note", "Editar nota"),
    ("Delete note", "Eliminar nota"),
    ("Write a note", "Escrever uma nota"),
    ("Loading notes…", "A carregar notas…"),
    ("No bookmarks yet", "Ainda sem marcadores"),
    ("No highlights yet", "Ainda sem destaques"),
    ("No highlights or bookmarks yet", "Ainda sem destaques nem marcadores"),
    ("Remove bookmark and its note?", "Remover marcador e a sua nota?"),
    (
        "This bookmark has a note. Removing the bookmark deletes the note too.",
        "Este marcador tem uma nota. Removê-lo apaga também a nota.",
    ),
    (
        "This page has several bookmarks, and one has a note. Removing them deletes the note too.",
        "Esta página tem vários marcadores e um tem nota. Removê-los apaga também a nota.",
    ),
    ("This highlight is no longer here.", "Este destaque já não existe aqui."),
    ("Go to note", "Ir para a nota"),
    ("This note has no text.", "Esta nota não tem texto."),
    ("Search in book", "Procurar no livro"),
    ("Type a word or phrase", "Escreva uma palavra ou frase"),
    ("Word or phrase", "Palavra ou frase"),
    ("Results", "Resultados"),
    ("Jump to page", "Ir para página"),
    ("Jump to passage", "Ir para passagem"),
    ("Back to where you were", "Voltar onde estava"),
    ("Locating…", "A localizar…"),
    ("A page without text", "Uma página sem texto"),
    ("ahead of this page", "à frente desta página"),
    ("behind this page", "atrás desta página"),
    ("Couldn't select text", "Não foi possível selecionar texto"),
    ("Couldn't save your place", "Não foi possível guardar a página"),
    ("Couldn't save text settings", "Não foi possível guardar o texto"),
    ("Couldn’t open this picture", "Não foi possível abrir esta imagem"),
    ("Couldn’t remember the highlight style", "Não foi possível guardar o estilo"),
    ("Saved after retry", "Guardado após nova tentativa"),
    (
        "Highlights aren't ready to save yet. Try again in a moment.",
        "Os destaques ainda não estão prontos. Tente novamente dentro de instantes.",
    ),
    // Dictionary & Translate
    ("Dictionary", "Dicionário"),
    ("Dictionaries", "Dicionários"),
    ("Dict", "Dic."),
    ("Lookup", "Consulta"),
    ("Look up", "Consultar"),
    ("Look up a word", "Consultar palavra"),
    ("Look up word", "Consultar palavra"),
    ("Looking up…", "A consultar…"),
    ("Word", "Palavra"),
    ("Extend", "Alargar"),
    ("Translate", "Traduzir"),
    ("Translate text", "Traduzir texto"),
    ("Translating…", "A traduzir…"),
    ("Translate into which language?", "Traduzir para que idioma?"),
    ("Choose language", "Escolher idioma"),
    ("Detect automatically", "Detetar automaticamente"),
    ("Wiki", "Wiki"),
    ("Wikipedia", "Wikipédia"),
    ("Search Wikipedia", "Procurar na Wikipédia"),
    ("Searching…", "A procurar…"),
    ("No article found", "Artigo não encontrado"),
    ("This article has no text to show.", "Este artigo não tem texto para mostrar."),
    ("Manage dictionaries", "Gerir dicionários"),
    ("Get dictionaries", "Obter dicionários"),
    ("Free dictionaries to download", "Dicionários gratuitos para transferir"),
    ("Other matches", "Outros resultados"),
    (
        "No definition found. Edit the word above, or switch dictionary sets.",
        "Sem definição. Edite a palavra acima ou mude de dicionário.",
    ),
    ("No definition found. Try another dictionary set.", "Sem definição. Tente outro conjunto de dicionários."),
    (
        "All dictionaries are disabled. Open Dictionaries to enable one.",
        "Todos os dicionários estão desativados. Abra Dicionários para ativar um.",
    ),
    ("Choose a set for this book", "Escolha um conjunto para este livro"),
    ("This book", "Este livro"),
    ("Current", "Atual"),
    ("Chosen", "Escolhido"),
    ("Edit the words above to look them up.", "Edite as palavras acima para consultar."),
    ("Edit the words above to translate them.", "Edite as palavras acima para traduzir."),
    ("Edit the words above, or choose another language.", "Edite as palavras acima ou escolha outro idioma."),
    (
        "It’s in the language you translate into. Choose another one for it.",
        "Já está no idioma de destino. Escolha outro idioma.",
    ),
    ("Google Translate", "Google Tradutor"),
    ("No setup needed", "Sem configuração necessária"),
    ("With your API key", "Com a sua chave API"),
    (
        "Search incomplete: some dictionaries couldn’t be read. Open Manage dictionaries for details.",
        "Pesquisa incompleta: alguns dicionários não puderam ser lidos.",
    ),
    (
        "Couldn’t read this entry. Open Manage dictionaries for details, or choose another result.",
        "Não foi possível ler esta entrada.",
    ),
    ("Checking dictionaries…", "A verificar dicionários…"),
    ("Dictionary details", "Detalhes do dicionário"),
    ("Dictionary folders", "Pastas de dicionários"),
    ("Dictionary problems", "Problemas de dicionários"),
    ("Dictionary set", "Conjunto de dicionários"),
    ("New set", "Novo conjunto"),
    ("Rename set", "Mudar nome do conjunto"),
    ("Delete set", "Eliminar conjunto"),
    ("Set name", "Nome do conjunto"),
    ("Enter a set name", "Escreva um nome"),
    ("Set languages", "Definir idiomas"),
    ("Languages", "Idiomas"),
    ("Language codes", "Códigos de idioma"),
    ("Edit language codes", "Editar códigos de idioma"),
    ("No languages assigned", "Sem idiomas atribuídos"),
    ("No assigned languages", "Sem idiomas atribuídos"),
    ("Unassigned", "Não atribuído"),
    ("Missing", "Em falta"),
    ("Missing dictionary", "Dicionário em falta"),
    ("Forget dictionary", "Esquecer dicionário"),
    ("Retry reading", "Tentar ler novamente"),
    ("Word forms", "Formas de palavras"),
    ("Lookup card", "Cartão de consulta"),
    ("Opens away from the word", "Abre longe da palavra"),
    ("Off: the small card opens away from the word", "Desligado: o cartão pequeno abre longe da palavra"),
    ("Built-in", "Integrado"),
    ("Built into Verso.", "Integrado no Verso."),
    ("Options", "Opções"),
    ("None installed", "Nenhum instalado"),
    ("Not installed", "Não instalado"),
    ("No dictionaries", "Sem dicionários"),
    ("Not found", "Não encontrado"),
    ("No dictionaries match", "Nenhum dicionário encontrado"),
    ("No dictionaries to show", "Sem dicionários para mostrar"),
    ("Language or dictionary", "Idioma ou dicionário"),
    ("In your books’ languages", "Nos idiomas dos seus livros"),
    ("Other languages", "Outros idiomas"),
    ("Getting the list of dictionaries…", "A obter lista de dicionários…"),
    ("Checking for new dictionaries…", "A procurar novos dicionários…"),
    (
        "Dictionaries install in the background and are ready at once. Tap one for details.",
        "Os dicionários instalam-se em segundo plano. Toque num para detalhes.",
    ),
    (
        "Lookups try the numbered dictionaries in order. Tap a circle to turn one on or off.",
        "As consultas seguem a ordem numerada. Toque num círculo para ativar ou desativar.",
    ),
    (
        "Changes save immediately. Tap a row to manage it.",
        "As alterações guardam-se de imediato. Toque numa linha para gerir.",
    ),
    (
        "No dictionaries found. Add a folder or copy StarDict files into Verso’s dictionaries folder.",
        "Nenhum dicionário encontrado. Adicione uma pasta ou copie ficheiros StarDict.",
    ),
    ("Always at the bottom", "Sempre no fundo"),
    ("Fallback for books without an assigned set", "Alternativa para livros sem conjunto"),
    // OPDS (including common Grimmory / Calibre-Web navigation strings)
    ("Grimmory Catalog", "Catálogo Grimmory"),
    ("All Books", "Todos os livros"),
    ("Browse all available books", "Ver todos os livros disponíveis"),
    ("Recently Added", "Adicionados recentemente"),
    ("Recently Added Books", "Livros adicionados recentemente"),
    ("Recently added books", "Livros adicionados recentemente"),
    ("Libraries", "Bibliotecas"),
    ("Browse books by library", "Ver livros por biblioteca"),
    ("Shelves", "Estantes"),
    ("Browse your personal shelves", "Ver as suas estantes pessoais"),
    ("Personal shelf collection", "Coleção de estante pessoal"),
    ("Favorites", "Favoritos"),
    ("Magic Shelves", "Estantes mágicas"),
    ("Browse your smart, dynamic shelves", "Ver estantes dinâmicas"),
    ("Browse books by author", "Ver livros por autor"),
    ("Browse books by series", "Ver livros por série"),
    ("Surprise Me", "Surpreende-me"),
    ("25 random books from the catalog", "25 livros aleatórios do catálogo"),
    ("Choose an OPDS catalog to browse.", "Escolha um catálogo OPDS para navegar."),
    (
        "Tap a book to download · Long-press for details.",
        "Toque num livro para transferir · Prima sem soltar para detalhes.",
    ),
    ("Tap a category to browse, or use Search above.", "Toque numa categoria ou use Procurar acima."),
    ("Search catalog", "Procurar no catálogo"),
    ("Loading catalog…", "A carregar catálogo…"),
    ("Next page", "Página seguinte"),
    ("Load more from server", "Carregar mais do servidor"),
    ("No OPDS catalogs configured", "Sem catálogos OPDS configurados"),
    ("No books or categories in this feed.", "Sem livros nem categorias neste catálogo."),
    ("No supported book format for this entry", "Formato de livro não suportado"),
    (
        "Already downloaded (long-press to download again)",
        "Já transferido (prima sem soltar para transferir novamente)",
    ),
    ("Already downloading", "Já está a transferir"),
    ("Download cancelled", "Transferência cancelada"),
    ("Download cancelled.", "Transferência cancelada."),
    ("Wi-Fi is off. Turn it on to browse OPDS.", "O Wi-Fi está desligado. Ligue-o para navegar no OPDS."),
    ("Wi-Fi is still connecting. Try again in a moment.", "O Wi-Fi ainda está a ligar. Tente dentro de instantes."),
    (
        "Couldn’t connect to Wi-Fi. Check that a saved network is in range.",
        "Não foi possível ligar ao Wi-Fi. Verifique se há uma rede guardada ao alcance.",
    ),
    ("Couldn’t reach the OPDS server.", "Não foi possível contactar o servidor OPDS."),
    (
        "Couldn’t connect securely. Check the device’s date and time.",
        "Ligação segura falhou. Verifique a data e hora do dispositivo.",
    ),
    (
        "Authentication failed. Check username and password in settings.json.",
        "Autenticação falhou. Verifique utilizador e palavra-passe em settings.json.",
    ),
    ("Not found on the OPDS server (HTTP 404).", "Não encontrado no servidor OPDS (HTTP 404)."),
    ("The OPDS URL is not HTTPS.", "O endereço OPDS não usa HTTPS."),
    ("The server took too long to answer.", "O servidor demorou demasiado a responder."),
    ("The server’s response was too large.", "A resposta do servidor é demasiado grande."),
    // Settings categories, pages, rows & notes
    ("Search settings", "Procurar definições"),
    ("Settings search", "Procurar definições"),
    ("No settings match", "Nenhuma definição encontrada"),
    ("Display", "Ecrã"),
    ("Interface", "Interface"),
    ("Interface font", "Tipo de letra da interface"),
    ("Language", "Idioma"),
    ("Wi-Fi & transfer", "Wi-Fi e transferência"),
    ("Dictionaries & translation", "Dicionários e tradução"),
    ("Updates & downloads", "Atualizações e transferências"),
    ("Updates", "Atualizações"),
    ("Downloads", "Transferências"),
    ("Help", "Ajuda"),
    ("Advanced", "Avançado"),
    ("Developer", "Programador"),
    ("For developers", "Para programadores"),
    ("Setup and problem reports", "Configuração e relatórios"),
    ("Library folders", "Pastas da biblioteca"),
    ("Folder previews", "Pré-visualização de pastas"),
    ("Progress bars", "Barras de progresso"),
    ("Progress bar style", "Estilo da barra de progresso"),
    ("Series numbers on covers", "Números de série nas capas"),
    ("From each book’s series metadata.", "Dos metadados de série de cada livro."),
    ("Text files", "Ficheiros de texto"),
    ("Show text files", "Mostrar ficheiros de texto"),
    ("Minimum size", "Tamanho mínimo"),
    ("Minimum size in KB", "Tamanho mínimo em KB"),
    ("Size in KB", "Tamanho em KB"),
    ("Any size", "Qualquer tamanho"),
    ("Enter 0 to 100,000", "Introduza 0 a 100 000"),
    (
        "Verso lists .txt files of at least this size. Files named README, LICENSE and similar are always hidden. 0 shows every size.",
        "O Verso mostra ficheiros .txt com pelo menos este tamanho. README, LICENSE e semelhantes ficam ocultos. 0 mostra todos.",
    ),
    ("Applies to all books", "Aplica-se a todos os livros"),
    ("Tap zones", "Zonas de toque"),
    ("Standard", "Padrão"),
    ("Halves", "Metades"),
    ("Left-handed", "Canhoto"),
    (
        "Tap the left side to go back and anywhere else to go forward.",
        "Toque à esquerda para recuar e noutro ponto para avançar.",
    ),
    (
        "Tap the right side to go back and anywhere else to go forward.",
        "Toque à direita para recuar e noutro ponto para avançar.",
    ),
    (
        "Tap the left half to go back and the right half to go forward.",
        "Toque na metade esquerda para recuar e na direita para avançar.",
    ),
    ("Tap the top-right corner to bookmark", "Toque no canto superior direito para marcar"),
    ("Each button turns the other way", "Inverte os botões de página"),
    ("Each button turns the other way.", "Cada botão vira para o lado oposto."),
    ("Confirm before exiting", "Confirmar antes de sair"),
    (
        "Ask before closing Verso, and whether to stop SSH if it’s running.",
        "Pergunta antes de fechar o Verso e se deve parar o SSH.",
    ),
    ("Keyboard layouts", "Teclados"),
    (
        "With more than one on, the globe key on the keyboard switches between them.",
        "Com mais do que um ativo, a tecla globo alterna entre eles.",
    ),
    ("Style", "Estilo"),
    ("Colour", "Cor"),
    (
        "Highlight saves new highlights in this style and colour. Picking a style or colour in a highlight’s details, or by long-pressing Highlight, also changes them here.",
        "Os novos destaques usam este estilo e cor. Alterá-los num destaque também atualiza aqui.",
    ),
    (
        "Highlight saves new highlights in this style. Picking a style in a highlight’s details, or by long-pressing Highlight, also changes it here.",
        "Os novos destaques usam este estilo. Alterá-lo num destaque também atualiza aqui.",
    ),
    ("Auto-rotate", "Rotação automática"),
    ("Auto-rotate in portrait", "Rotação automática na vertical"),
    ("Auto-rotate in landscape", "Rotação automática na horizontal"),
    (
        "Portrait and Landscape keep that shape and only turn upside down.",
        "Vertical e Horizontal mantêm essa forma e só rodam ao contrário.",
    ),
    ("Tap the side that should be the top.", "Toque no lado que deve ficar em cima."),
    ("Full page refresh", "Atualização completa da página"),
    ("Full refresh", "Atualização completa"),
    ("Full refresh in dark mode", "Atualização completa em modo escuro"),
    ("Every page", "Todas"),
    ("Every 6", "A cada 6"),
    ("Every 12", "A cada 12"),
    ("Every 24", "A cada 24"),
    ("As light", "Como claro"),
    ("Never", "Nunca"),
    ("A swipe across the page as it turns.", "Um deslize na página ao virar."),
    ("Use dark mode", "Usar modo escuro"),
    ("Preset", "Predefinição"),
    ("Dark mode preset", "Predefinição de modo escuro"),
    ("Fewer flashes", "Menos piscadelas"),
    ("Balanced", "Equilibrado"),
    ("Less ghosting", "Menos sombras"),
    ("Flash chapter starts", "Atualizar início de capítulo"),
    ("Flash chapter starts in dark mode", "Atualizar início de capítulo no modo escuro"),
    ("Pictures and covers", "Imagens e capas"),
    ("Pictures and covers in dark mode", "Imagens e capas no modo escuro"),
    ("No flash", "Sem piscar"),
    ("Changed area", "Área alterada"),
    ("Full flash", "Ecrã inteiro"),
    (
        "Dark mode never flashes. Ghosting builds up over pages and pictures.",
        "O modo escuro nunca pisca. Podem acumular-se sombras.",
    ),
    (
        "Flashes as often as light mode, and only the changed parts of pictures. The default.",
        "Pisca como no modo claro e apenas nas áreas alteradas. Predefinido.",
    ),
    (
        "Flashes every 12 pages, at chapter starts and on pictures. The least ghosting.",
        "Pisca a cada 12 páginas, capítulos e imagens. Menos sombras.",
    ),
    ("Clears ghosting. Chapters and pictures always flash.", "Limpa sombras. Capítulos e imagens piscam sempre."),
    (
        "Your own mix. Tap a preset to start over from one.",
        "Combinação personalizada. Toque numa predefinição para repor.",
    ),
    ("Top Drawer tiles", "Atalhos do menu superior"),
    ("SHOWN", "MOSTRADOS"),
    ("Shown", "Mostrados"),
    ("MORE TILES", "MAIS ATALHOS"),
    ("More tiles", "Mais atalhos"),
    ("Always last", "Sempre no fim"),
    ("Up to 8 tiles. Turn one off first.", "Até 8 atalhos. Desative um primeiro."),
    ("Switch Wi-Fi on or off", "Ligar ou desligar o Wi-Fi"),
    ("Switch Bluetooth on or off", "Ligar ou desligar o Bluetooth"),
    ("Switch dark mode on or off", "Ligar ou desligar o modo escuro"),
    ("Turn the screen", "Rodar o ecrã"),
    ("Clear ghosting", "Limpar sombras do ecrã"),
    ("Books and files from a browser", "Livros e ficheiros num navegador"),
    ("Browse and download OPDS books", "Explorar e transferir livros OPDS"),
    ("Developer access over Wi-Fi", "Acesso de programador por Wi-Fi"),
    ("Switch the animation on or off", "Ligar ou desligar a animação"),
    ("Like the power button", "Como o botão de energia"),
    ("Back to the Kindle home", "Voltar ao ecrã inicial do Kindle"),
    ("Save a problem report", "Guardar relatório de problemas"),
    ("Sleep screen", "Ecrã de suspensão"),
    ("Sleep screen shows", "O ecrã de suspensão mostra"),
    ("Show", "Mostrar"),
    ("Book cover", "Capa do livro"),
    ("Pictures", "Imagens"),
    ("Order", "Ordem"),
    ("In order", "Por ordem"),
    ("Shuffle", "Aleatório"),
    ("Background", "Fundo"),
    ("White", "Branco"),
    ("Black", "Preto"),
    ("Transparent", "Transparente"),
    ("Sleep picture order", "Ordem das imagens"),
    ("Sleep picture fit", "Ajuste da imagem"),
    ("Sleep picture background", "Fundo da imagem"),
    ("Cover of the most recently read book.", "Capa do livro lido mais recentemente."),
    ("Cover while reading", "Capa durante a leitura"),
    (
        "The cover of the book you’re reading or read last. For your own pictures, choose Pictures.",
        "A capa do livro atual ou último lido. Para imagens próprias, escolha Imagens.",
    ),
    (
        "Shows through transparent parts of pictures and Fit’s bars. Transparent shows the screen you left.",
        "Aparece nas partes transparentes e margens. Transparente mostra o ecrã anterior.",
    ),
    ("No pictures ready: the book cover shows instead", "Sem imagens prontas: mostra a capa do livro"),
    (
        "Put PNG or JPEG pictures in verso/sleep over USB, or with Wi-Fi transfer → Files → Sleep pictures.",
        "Coloque imagens PNG ou JPEG em verso/sleep por USB ou Transferência Wi-Fi.",
    ),
    ("Icon", "Ícone"),
    ("Stack", "Pilha"),
    ("Latest", "Recentes"),
    ("Folder icon and book count.", "Ícone de pasta e número de livros."),
    ("Three stacked covers, most recently read in front.", "Três capas empilhadas, a mais recente à frente."),
    ("Four covers in a grid, most recently read first.", "Quatro capas em grelha, as mais recentes primeiro."),
    ("No bars", "Sem barras"),
    ("Solid", "Sólida"),
    ("Dotted", "Pontilhada"),
    ("Bar length follows book length", "Comprimento proporcional ao livro"),
    ("Longer books get longer bars.", "Livros maiores têm barras mais longas."),
    (
        "Shows recently opened books, or unopened books when nothing is in progress.",
        "Mostra livros abertos recentemente ou por ler.",
    ),
    (
        "Shows the Reading stats card at the bottom of Home. Reading time is still recorded.",
        "Mostra o cartão de estatísticas no fundo do Início. O tempo continua a ser registado.",
    ),
    (
        "Verso shows EPUB, PDF, FB2, comic, Markdown and text books from the folders switched on here, and their subfolders. Switching one off keeps its books and reading progress on the Kindle.",
        "O Verso mostra livros EPUB, PDF, FB2, BD, Markdown e texto das pastas ativas e subpastas. Desativar mantém os livros no Kindle.",
    ),
    ("Automatic Wi-Fi", "Wi-Fi automático"),
    (
        "Turns Wi-Fi on when something needs it and off 3 minutes later.",
        "Liga o Wi-Fi quando necessário e desliga-o 3 minutos depois.",
    ),
    ("Checking Wi-Fi…", "A verificar Wi-Fi…"),
    ("Off. Turn on to use a saved Wi-Fi network.", "Desligado. Ligue para usar uma rede Wi-Fi guardada."),
    ("On. Uses networks saved in Kindle settings.", "Ligado. Usa as redes guardadas nas definições do Kindle."),
    ("On. Waiting for Wi-Fi to connect…", "Ligado. À espera de ligação Wi-Fi…"),
    (
        "On, but Wi-Fi hasn’t connected. Check the network in Kindle settings.",
        "Ligado, mas o Wi-Fi não ligou. Verifique a rede no Kindle.",
    ),
    ("On, but there’s no network. Turn on Wi-Fi to connect.", "Ligado, mas sem rede. Ligue o Wi-Fi para ligar."),
    ("On. Turning Wi-Fi off also stops SSH.", "Ligado. Desligar o Wi-Fi também para o SSH."),
    ("Auto. Off until something needs it.", "Auto. Desligado até ser necessário."),
    ("Auto. On while something needs it.", "Auto. Ligado enquanto for necessário."),
    ("On until the Kindle sleeps, then Auto.", "Ligado até o Kindle suspender, depois Auto."),
    ("SSH server", "Servidor SSH"),
    ("StarDict sets, order and folders", "Conjuntos StarDict, ordem e pastas"),
    ("Provider", "Fornecedor"),
    ("Translation provider", "Fornecedor de tradução"),
    ("Google", "Google"),
    (
        "Google Translate works out of the box with no setup.",
        "O Google Tradutor funciona de imediato sem configuração.",
    ),
    ("DeepL API key", "Chave API DeepL"),
    ("Enter DeepL API key", "Introduza a chave API DeepL"),
    ("Enter an API key", "Introduza uma chave API"),
    ("Type key", "Escrever chave"),
    ("Remove key", "Remover chave"),
    ("Remove DeepL key", "Remover chave DeepL"),
    ("DeepL API key saved", "Chave API DeepL guardada"),
    ("DeepL API key removed", "Chave API DeepL removida"),
    ("DeepL (no key)", "DeepL (sem chave)"),
    (
        "No DeepL API key saved — using Google Translate until you add one. Paste it in Wi-Fi transfer → Translate.",
        "Sem chave API DeepL — a usar Google Tradutor. Cole-a em Transferir Wi-Fi → Traduzir.",
    ),
    ("Check for updates", "Procurar atualizações"),
    ("Check automatically", "Procurar automaticamente"),
    ("Check for updates automatically", "Procurar atualizações automaticamente"),
    ("Install update", "Instalar atualização"),
    ("Version", "Versão"),
    ("What’s new", "Novidades"),
    ("Off. Verso checks only when you ask.", "Desligado. O Verso só procura quando pedir."),
    ("Off for development installs.", "Desligado em versões de desenvolvimento."),
    (
        "Upstream updates are disabled on this custom build.",
        "As atualizações automáticas estão desativadas nesta versão personalizada.",
    ),
    ("Run setup again", "Executar configuração novamente"),
    ("Starts the next time you open Verso.", "Começa da próxima vez que abrir o Verso."),
    (
        "The first-time pages again: library folders, turning pages, your page and KOReader.",
        "Mostra novamente o assistente inicial: pastas, virar páginas e KOReader.",
    ),
    ("Create problem report", "Criar relatório de problemas"),
    ("Creating problem report…", "A criar relatório…"),
    ("Creating report…", "A criar relatório…"),
    ("Problem report saved", "Relatório de problemas guardado"),
    (
        "A text file with the version, settings and recent log, for a bug report. Book names are left out.",
        "Ficheiro de texto com versão, definições e registo recente (sem nomes de livros).",
    ),
    ("Text shaping", "Formatação de texto"),
    ("FreeType", "FreeType"),
    ("Full", "Completa"),
    ("Hanging punctuation", "Pontuação saliente"),
    ("Punctuation at line ends hangs into the margin.", "A pontuação no fim da linha avança para a margem."),
    ("Both apply from the next book you open.", "Ambos aplicam-se no próximo livro que abrir."),
    (
        "The simplest shaping. Books lay out about three times faster, but without ligatures, and spacing and hyphenation can look rougher.",
        "Mais simples e rápida, mas sem ligaduras e com espaçamento menos fino.",
    ),
    (
        "HarfBuzz with kerning but no ligatures. Lines break as with Full, and books lay out 10–30% faster. The default.",
        "HarfBuzz com kerning sem ligaduras, 10–30% mais rápido. Predefinido.",
    ),
    (
        "HarfBuzz with ligatures such as “fi” and “Th”, and full support for scripts like Arabic or Hindi. The slowest to lay out a book.",
        "HarfBuzz completo com ligaduras e suporte a todos os alfabetos. Mais lento.",
    ),
    ("KOReader progress", "Progresso do KOReader"),
    ("KOReader check", "Verificar KOReader"),
    ("Check KOReader progress", "Verificar progresso do KOReader"),
    (
        "When you open a book, offer KOReader’s newer position.",
        "Ao abrir um livro, sugerir a posição mais recente do KOReader.",
    ),
    ("KOReader import", "Importar do KOReader"),
    ("Import from KOReader", "Importar do KOReader"),
    ("Developer mode on", "Modo de programador ligado"),
    ("Developer mode off", "Modo de programador desligado"),
    ("Keep awake", "Manter acordado"),
    (
        "No idle sleep until the Kindle restarts. The power button and a sleep cover don’t work meanwhile.",
        "Sem suspensão automática até reiniciar o Kindle.",
    ),
    // Prompts & Exit & USB
    ("Exit Verso?", "Sair do Verso?"),
    ("You’ll return to the Kindle’s home screen.", "Vai regressar ao ecrã inicial do Kindle."),
    ("SSH is still running", "O SSH continua ativo"),
    (
        "SSH will keep running after Verso closes. Stop it to close remote connections, or exit and leave it running.",
        "O SSH continuará ativo após fechar o Verso. Pare-o ou saia mantendo-o ligado.",
    ),
    ("Stop and exit", "Parar e sair"),
    ("Stopping SSH…", "A parar SSH…"),
    ("USB connected", "USB ligado"),
    (
        "Verso keeps your books available while charging. Exit to transfer books from your computer.",
        "O Verso mantém os livros disponíveis enquanto carrega. Saia para transferir ficheiros do computador.",
    ),
    ("Exit to connect to computer", "Sair para ligar ao computador"),
    ("Keep reading", "Continuar a ler"),
    ("Not tested on this Kindle yet", "Ainda não testado neste Kindle"),
    // Wi-Fi transfer
    ("On your phone or computer, open", "No telemóvel ou computador, abra"),
    ("Code", "Código"),
    (
        "Same Wi-Fi network only. The QR code includes the code.",
        "Apenas na mesma rede Wi-Fi. O código QR inclui o código.",
    ),
    ("Books and dictionaries you send show up here.", "Os livros e dicionários enviados aparecem aqui."),
    ("Received", "Recebidos"),
    ("receiving…", "a receber…"),
    ("Stop Wi-Fi transfer?", "Parar transferência Wi-Fi?"),
    (
        "A file is still being received. Stopping now will cancel it.",
        "Ainda está a receber um ficheiro. Parar agora vai cancelá-lo.",
    ),
    ("Wi-Fi transfer stopped", "Transferência Wi-Fi parada"),
    (
        "It stops after 10 minutes without activity, to save battery.",
        "Para após 10 minutos sem atividade para poupar bateria.",
    ),
    ("It stops while the Kindle sleeps.", "Para quando o Kindle entra em suspensão."),
    ("Wi-Fi hasn’t connected", "O Wi-Fi não ligou"),
    (
        "Check the network in Kindle settings, then try again.",
        "Verifique a rede nas definições do Kindle e tente novamente.",
    ),
    ("Turning on Wi-Fi…", "A ligar o Wi-Fi…"),
    ("Couldn’t turn on Wi-Fi", "Não foi possível ligar o Wi-Fi"),
    ("Try again, or turn Wi-Fi on in Kindle settings.", "Tente novamente ou ligue o Wi-Fi nas definições do Kindle."),
    ("Couldn’t start Wi-Fi transfer", "Não foi possível iniciar a transferência Wi-Fi"),
    ("Port 80 is in use", "A porta 80 está em uso"),
    ("Another program on the Kindle is using it.", "Outro programa no Kindle está a usá-la."),
    ("Keep waiting", "Continuar à espera"),
    ("Restart", "Reiniciar"),
    ("Restart Verso to apply changes", "Reinicie o Verso para aplicar alterações"),
    ("Verso may save over your changes until it starts again.", "O Verso pode sobrescrever alterações até reiniciar."),
    // Setup wizard
    ("Welcome", "Bem-vindo"),
    (
        "A few choices before you start. Each one can be changed later in Settings.",
        "Algumas escolhas antes de começar. Pode alterar tudo depois nas Definições.",
    ),
    ("Skip setup", "Ignorar configuração"),
    ("Add another folder…", "Adicionar outra pasta…"),
    ("Waiting for the library scan…", "À espera da análise da biblioteca…"),
    (
        "Verso shows EPUB, PDF, FB2, comic, Markdown and text books in the folders switched on here, and in their subfolders.",
        "O Verso mostra livros EPUB, PDF, FB2, BD, Markdown e texto das pastas ativas e subpastas.",
    ),
    ("Turning pages", "Virar páginas"),
    (
        "Tap the page above to try it. Swiping left or right also turns pages.",
        "Toque na página acima para testar. Deslizar para a esquerda ou direita também vira páginas.",
    ),
    ("Tap the top-right corner to bookmark a page.", "Toque no canto superior direito para marcar uma página."),
    ("Tap it again to remove the bookmark.", "Toque novamente para remover o marcador."),
    ("Back: the previous page.", "Voltar: página anterior."),
    ("Next: the next page.", "Seguinte: página seguinte."),
    ("Menu: contents, notes, text size and more.", "Menu: índice, notas, tamanho da letra e mais."),
    ("Bookmark: marks the page, or removes its mark.", "Marcador: marca ou desmarca a página."),
    ("Your page", "A sua página"),
    ("From KOReader", "Do KOReader"),
    (
        "Bring reading progress, highlights, notes and bookmarks over from KOReader, for every book in your library.",
        "Importe progresso, destaques, notas e marcadores do KOReader.",
    ),
    ("Ready", "Pronto"),
    ("Swipe down from the top for light, Wi-Fi and Settings.", "Deslize do topo para luz, Wi-Fi e Definições."),
    ("Tap the middle of a page for the menu.", "Toque no centro de uma página para o menu."),
    (
        "Long-press a word to look it up in the dictionary.",
        "Prima sem soltar numa palavra para consultar o dicionário.",
    ),
    ("Run setup again: Settings → Help.", "Repetir configuração: Definições → Ajuda."),
    ("Menu", "Menu"),
    // Reading stats
    ("Overview", "Resumo"),
    ("Calendar", "Calendário"),
    ("Week", "Semana"),
    ("Month", "Mês"),
    ("Year", "Ano"),
    ("All-time", "Todo"),
    ("Daily reading", "Leitura diária"),
    ("Weekly reading", "Leitura semanal"),
    ("Monthly reading", "Leitura mensal"),
    ("Yearly reading", "Leitura anual"),
    ("Daily goal: ", "Meta diária: "),
    ("Daily reading goal", "Meta diária de leitura"),
    ("Set goal", "Definir meta"),
    ("Streak: ", "Série: "),
    ("Longest: ", "Recorde: "),
    ("Time read", "Tempo lido"),
    ("Pages read", "Páginas lidas"),
    ("Days read", "Dias lidos"),
    ("Books finished", "Livros terminados"),
    ("Avg / reading day", "Média / dia lido"),
    ("Reading pace", "Ritmo de leitura"),
    ("Reading again", "A reler"),
    ("Group by book", "Agrupar por livro"),
    ("Tap a day for sessions", "Toque num dia para ver sessões"),
    ("No reading stats yet", "Ainda sem estatísticas de leitura"),
    (
        "Open a book and read a few pages. Your reading time, streaks and history will appear here.",
        "Abra um livro e leia algumas páginas. O tempo de leitura, séries e histórico aparecem aqui.",
    ),
    ("No books finished yet.", "Ainda nenhum livro terminado."),
    ("No books read yet.", "Ainda nenhum livro lido."),
    ("No reading recorded on this day.", "Sem leitura registada neste dia."),
    (
        "No reading time was recorded in Verso (imported or finished earlier).",
        "Sem tempo registado no Verso (importado ou terminado antes).",
    ),
    ("No sessions", "Sem sessões"),
    ("No time logged", "Sem tempo registado"),
    ("Removed", "Removido"),
    ("Removed from library", "Removido da biblioteca"),
    ("Less", "Menos"),
    ("More", "Mais"),
    ("Mon", "Seg"),
    ("Tue", "Ter"),
    ("Wed", "Qua"),
    ("Thu", "Qui"),
    ("Fri", "Sex"),
    ("Sat", "Sáb"),
    ("Sun", "Dom"),
    ("January", "Janeiro"),
    ("February", "Fevereiro"),
    ("March", "Março"),
    ("April", "Abril"),
    ("May", "Maio"),
    ("June", "Junho"),
    ("July", "Julho"),
    ("August", "Agosto"),
    ("September", "Setembro"),
    ("October", "Outubro"),
    ("November", "Novembro"),
    ("December", "Dezembro"),
    // App toasts & errors
    ("Can't sleep while Keep awake is on", "Não pode suspender com Manter acordado ligado"),
    ("Can't sleep while an update downloads", "Não pode suspender durante uma transferência"),
    ("Couldn't put the Kindle to sleep", "Não foi possível suspender o Kindle"),
    ("Couldn't save dark mode", "Não foi possível guardar o modo escuro"),
    ("Couldn't save orientation", "Não foi possível guardar a orientação"),
    ("Couldn't save auto-rotate", "Não foi possível guardar a rotação automática"),
    ("Couldn't save page turn animation", "Não foi possível guardar a animação"),
    ("Couldn't save the page buttons", "Não foi possível guardar os botões de página"),
    ("Couldn't create problem report", "Não foi possível criar o relatório"),
    ("Couldn't start SSH", "Não foi possível iniciar o SSH"),
    ("Couldn't stop SSH", "Não foi possível parar o SSH"),
    ("Couldn't stop SSH. Wi-Fi left on.", "Não foi possível parar o SSH. Wi-Fi mantido ligado."),
    ("Couldn't stop SSH. Try again or choose Exit.", "Não foi possível parar o SSH. Tente novamente ou escolha Sair."),
    ("Couldn't switch Bluetooth", "Não foi possível alterar o Bluetooth"),
    ("Couldn't switch Wi-Fi or SSH", "Não foi possível alterar Wi-Fi ou SSH"),
    ("Couldn't turn Bluetooth off", "Não foi possível desligar o Bluetooth"),
    ("Couldn't turn Bluetooth on", "Não foi possível ligar o Bluetooth"),
    ("Couldn't save the goal", "Não foi possível guardar a meta"),
    ("Couldn't save the setting", "Não foi possível guardar a definição"),
    ("Couldn’t save the setting", "Não foi possível guardar a definição"),
    (
        "Couldn't read Wi-Fi state. Reopen Settings to retry.",
        "Não foi possível ler o estado do Wi-Fi. Reabra as Definições.",
    ),
    // Settings short labels (used in summaries)
    ("dark mode", "modo escuro"),
    ("automatic", "automático"),
    ("bookmark corner", "canto marcador"),
    ("series numbers", "números de série"),
    ("hanging punctuation", "pontuação saliente"),
    ("Light text shaping", "formatação leve"),
    ("Full text shaping", "formatação completa"),
    ("FreeType text shaping", "formatação FreeType"),
    ("full refresh every page", "atualização em todas as páginas"),
    ("no full refresh", "sem atualização completa"),
    ("checks automatically", "procura automaticamente"),
    ("checks when you ask", "procura quando pedir"),
    ("folder icons", "ícones de pasta"),
    ("stacked covers", "capas empilhadas"),
    ("cover grids", "grelha de capas"),
    ("by length", "por tamanho"),
    // KOReader import
    ("Reading KOReader data…", "A ler dados do KOReader…"),
    ("No KOReader progress or highlights found.", "Nenhum progresso ou destaque do KOReader encontrado."),
    ("Nothing imported from KOReader", "Nada importado do KOReader"),
    ("Nothing to import: Verso already has all of it.", "Nada para importar: o Verso já tem tudo."),
    ("Imported one way; KOReader's files aren't changed.", "Só de leitura; os ficheiros do KOReader não mudam."),
    ("One-way import. KOReader files stay untouched.", "Só de leitura. Os ficheiros do KOReader não mudam."),
    (
        "KOReader keeps each book's progress and highlights in a .sdr folder beside the book.",
        "O KOReader guarda dados numa pasta .sdr junto ao livro.",
    ),
    ("Couldn't import from KOReader.", "Não foi possível importar do KOReader."),
    ("Couldn't read KOReader data.", "Não foi possível ler os dados do KOReader."),
    ("Preview import", "Pré-visualizar importação"),
    ("Confirm import", "Confirmar importação"),
    ("Reading and validating…", "A ler e validar…"),
    ("Unresolved", "Não resolvidos"),
    // Downloads / updates
    ("Checking for downloads…", "A procurar transferências…"),
    ("No downloads yet", "Ainda sem transferências"),
    (
        "Optional fonts and word forms show up here when a release offers them.",
        "Tipos de letra e formas de palavras opcionais aparecem aqui.",
    ),
    ("Update Verso first", "Atualize o Verso primeiro"),
    ("Go back", "Voltar atrás"),
    ("Going back…", "A voltar atrás…"),
    ("Skip this version", "Ignorar esta versão"),
    ("Updating…", "A atualizar…"),
    ("Checking the downloaded files…", "A verificar ficheiros transferidos…"),
    ("Getting ready…", "A preparar…"),
    ("Verso restarts in a moment.", "O Verso vai reiniciar dentro de instantes."),
    (
        "Your books, settings and reading positions stay as they are.",
        "Os seus livros, definições e posições de leitura mantêm-se intactos.",
    ),
    ("No notes for this release.", "Sem notas para esta versão."),
    ("Not checked yet.", "Ainda não verificado."),
    ("Up to date.", "Atualizado."),
    ("Start Verso normally to install updates.", "Inicie o Verso normalmente para instalar atualizações."),
    ("Waiting for the update check to finish…", "À espera que a verificação termine…"),
    ("Couldn't restart", "Não foi possível reiniciar"),
    (
        "Verso couldn't save your reading state, so it stayed open. The update is downloaded and installs when you try again.",
        "O Verso não conseguiu guardar o estado de leitura. A atualização está transferida e será instalada ao tentar novamente.",
    ),
    (
        "Verso restarts by itself once the download is complete. Your books, settings and reading positions stay as they are.",
        "O Verso reinicia automaticamente após a transferência. Os seus livros, definições e posições mantêm-se intactos.",
    ),
    ("Back to the previous version", "De volta à versão anterior"),
    ("Download undone", "Transferência anulada"),
    ("Wi-Fi is off. Turn it on to check.", "O Wi-Fi está desligado. Ligue-o para procurar."),
    ("Wi-Fi hasn’t connected to a network yet.", "O Wi-Fi ainda não está ligado a uma rede."),
    (
        "Couldn’t connect to Wi-Fi. Check that a saved network is in range.",
        "Não foi possível ligar ao Wi-Fi. Verifique se há uma rede guardada ao alcance.",
    ),
    ("The update server took too long to answer.", "O servidor de atualizações demorou demasiado a responder."),
    (
        "Couldn’t reach the update server. Is the network online?",
        "Não foi possível contactar o servidor de atualizações. A rede tem internet?",
    ),
    (
        "Couldn’t connect securely. Check the Kindle’s date and time.",
        "Não foi possível estabelecer ligação segura. Verifique a data e hora do Kindle.",
    ),
    ("No release was found on the update server.", "Nenhuma versão encontrada no servidor de atualizações."),
    (
        "The update server sent an unexpectedly large file.",
        "O servidor de atualizações enviou um ficheiro demasiado grande.",
    ),
    ("The update address isn’t secure (HTTPS).", "O endereço de atualização não é seguro (HTTPS)."),
    ("Couldn’t download the release information.", "Não foi possível transferir as informações da versão."),
    ("This build has no release keys, so it can’t check.", "Esta versão não tem chaves de verificação."),
    (
        "This release needs a newer Verso. Install it by hand.",
        "Esta atualização precisa de um Verso mais recente. Instale-a manualmente.",
    ),
    ("The release information is damaged.", "As informações da versão estão danificadas."),
    ("The release isn’t signed by Verso, so it was ignored.", "A versão não tem assinatura válida e foi ignorada."),
    (
        "The server offered an older release than before, so it was ignored.",
        "O servidor apresentou uma versão mais antiga e foi ignorada.",
    ),
    ("Wi-Fi is off", "Wi-Fi desligado"),
    ("Wi-Fi isn’t connected", "Wi-Fi sem ligação"),
    ("Couldn’t connect to Wi-Fi", "Sem ligação ao Wi-Fi"),
    ("Couldn’t connect securely", "Erro de ligação segura"),
    ("Couldn’t reach the update server", "Servidor de atualizações inacessível"),
    ("The update failed verification", "Falha na verificação da atualização"),
    ("This update can’t be installed", "Esta atualização não pode ser instalada"),
    ("The battery is low", "Bateria fraca"),
    ("Not enough space", "Espaço insuficiente"),
    ("Already up to date", "Já está atualizado"),
    ("A newer version came out", "Saiu uma versão mais recente"),
    ("Already installed", "Já instalado"),
    ("Not available", "Indisponível"),
    ("Already removed", "Já removido"),
    ("The download stopped", "A transferência parou"),
    ("Couldn’t save the update", "Não foi possível guardar a atualização"),
    ("Update cancelled", "Atualização cancelada"),
    (
        "Turn on Wi-Fi in Settings → Wi-Fi & transfer, then try again.",
        "Ligue o Wi-Fi em Definições → Wi-Fi e transferência e tente novamente.",
    ),
    (
        "Wi-Fi is on but hasn’t joined a network yet. Try again in a moment.",
        "O Wi-Fi está ligado mas ainda sem rede. Tente novamente dentro de instantes.",
    ),
    (
        "The release information was damaged, so nothing was downloaded. Try again later.",
        "As informações da versão estavam danificadas; nada foi transferido. Tente mais tarde.",
    ),
    (
        "The release isn’t signed by Verso, so nothing was downloaded.",
        "A versão não tem assinatura válida; nada foi transferido.",
    ),
    (
        "The Kindle’s storage filled up during the download. Remove some books and try again.",
        "O armazenamento do Kindle encheu durante a transferência. Remova alguns livros e tente novamente.",
    ),
    ("Verso is already up to date.", "O Verso já está atualizado."),
    (
        "This download needs the newest Verso. Update Verso, then try again.",
        "Esta transferência precisa da versão mais recente do Verso. Atualize primeiro.",
    ),
    ("This download is already installed.", "Esta transferência já está instalada."),
    ("This download isn’t offered any more.", "Esta transferência já não está disponível."),
    ("This download isn’t installed.", "Esta transferência não está instalada."),
    (
        "The download was interrupted. Try again to continue it.",
        "A transferência foi interrompida. Tente novamente para continuar.",
    ),
    (
        "The downloaded update was damaged, so nothing was changed. Try again later.",
        "A atualização transferida estava danificada; nada foi alterado. Tente mais tarde.",
    ),
    (
        "Couldn’t save the update on the Kindle’s storage.",
        "Não foi possível guardar a atualização no armazenamento do Kindle.",
    ),
    ("Update cancelled.", "Atualização cancelada."),
    // v0.3.0: Busy notices, Covers, Book margins, Page numbers, Progress sync
    ("Finding books", "A procurar livros"),
    ("Finding your books", "A procurar os seus livros"),
    ("Opening book", "A abrir livro"),
    ("CONTINUE READING", "CONTINUAR A LER"),
    ("Book margins", "Margens do livro"),
    ("Covers", "Capas"),
    ("Cover grids", "Grelha de capas"),
    ("Stacked covers", "Capas empilhadas"),
    ("Latest covers", "Capas recentes"),
    ("Folder icons", "Ícones de pasta"),
    ("Stretch covers to fill", "Esticar capas para preencher"),
    ("Fills the cover frame without margins.", "Preenche a moldura da capa sem margens."),
    ("stretched", "esticadas"),
    ("stretch covers", "esticar capas"),
    ("folder previews", "pré-visualização de pastas"),
    ("Fill the screen with the cover", "Preencher o ecrã com a capa"),
    ("Sleep cover fills the screen", "A capa de suspensão preenche o ecrã"),
    ("exit confirmation", "confirmação de saída"),
    ("Page numbers", "Numeração de páginas"),
    ("page numbers", "numeração de páginas"),
    ("Screen pages", "Páginas do ecrã"),
    ("Book pages", "Páginas do livro"),
    (
        "Used in Contents, the Reader Menu, and the lists of highlights and search results. Book pages are the publisher’s when the book has them.",
        "Usada no Índice, Menu do leitor, destaques e pesquisa. As páginas do livro são as da editora quando existem.",
    ),
    ("Progress sync", "Sincronização"),
    ("progress sync", "sincronização"),
    ("Sync", "Sincronizar"),
    ("Syncing…", "A sincronizar…"),
    ("Synced", "Sincronizado"),
    ("Sync now", "Sincronizar agora"),
    ("Sync your reading position now", "Sincronizar a posição de leitura agora"),
    ("Set up progress sync in Settings first", "Configure a sincronização nas Definições primeiro"),
    ("Automatic", "Automático"),
    ("Manual", "Manual"),
    ("Other", "Outro"),
    ("Always", "Sempre"),
    ("Not set", "Não definido"),
    (
        "Pick up where you left off on a phone, a web reader or another e-reader, through a BookOrbit or KOReader sync server.",
        "Continue onde parou noutro dispositivo através de um servidor BookOrbit ou KOReader.",
    ),
    ("Check the server", "Verificar o servidor"),
    ("Send my position", "Enviar a minha posição"),
    ("Server", "Servidor"),
    ("Sync server", "Servidor de sincronização"),
    ("Sync server address", "Endereço do servidor de sincronização"),
    ("Sync options", "Opções de sincronização"),
    ("sync options", "opções de sincronização"),
    ("Sends positions not sent yet and checks the open book.", "Envia posições pendentes e verifica o livro aberto."),
    (
        "Wrong username or password. Automatic sync waits until you change the login.",
        "Utilizador ou palavra-passe incorretos. A sincronização automática aguarda até alterar o início de sessão.",
    ),
    ("check only", "só verificar"),
    ("send only", "só enviar"),
    ("login not set", "sem início de sessão"),
    ("just now", "agora mesmo"),
    ("1 hour ago", "há 1 hora"),
    ("today", "hoje"),
    ("yesterday", "ontem"),
    ("earlier", "antes"),
    (
        "This server isn’t encrypted: your login and positions can be read on the network.",
        "Este servidor não é encriptado: o início de sessão e as posições podem ser lidos na rede.",
    ),
    (
        "KOReader’s public server. Create the account in KOReader first.",
        "Servidor público do KOReader. Crie primeiro a conta no KOReader.",
    ),
    ("Address", "Endereço"),
    ("Server address", "Endereço do servidor"),
    ("Username", "Utilizador"),
    ("Password", "Palavra-passe"),
    ("Username and password", "Utilizador e palavra-passe"),
    ("Test connection", "Testar ligação"),
    ("Testing the connection…", "A testar a ligação…"),
    ("Connected", "Ligado"),
    ("Connected: the address and login work.", "Ligado: o endereço e o início de sessão funcionam."),
    ("Couldn't reach the server", "Não foi possível contactar o servidor"),
    ("Couldn't reach the server.", "Não foi possível contactar o servidor."),
    ("Checks the address and login without syncing.", "Verifica o endereço e o início de sessão sem sincronizar."),
    ("Enter a password", "Introduza uma palavra-passe"),
    ("An address can’t contain spaces", "Um endereço não pode conter espaços"),
    ("Start the address with https:// or http://", "Comece o endereço com https:// ou http://"),
    ("the sync server", "o servidor de sincronização"),
    ("the sync address", "o endereço de sincronização"),
    ("the sync username", "o utilizador de sincronização"),
    ("the sync password", "a palavra-passe de sincronização"),
    ("Wrong username or password", "Utilizador ou palavra-passe incorretos"),
    ("Wrong username or password.", "Utilizador ou palavra-passe incorretos."),
    ("The server refused access", "O servidor recusou o acesso"),
    ("The server refused access.", "O servidor recusou o acesso."),
    ("The server is busy", "O servidor está ocupado"),
    ("The server is busy.", "O servidor está ocupado."),
    ("The server's answer couldn't be read", "Não foi possível ler a resposta do servidor"),
    ("The server's answer couldn't be read.", "Não foi possível ler a resposta do servidor."),
    ("Progress sync is off", "A sincronização está desligada"),
    ("Progress sync is off.", "A sincronização está desligada."),
    ("Server login isn't set", "Início de sessão do servidor não definido"),
    ("Server login isn't set.", "Início de sessão do servidor não definido."),
    ("Check when a book opens", "Verificar ao abrir um livro"),
    ("Check when the Kindle wakes", "Verificar ao acordar o Kindle"),
    ("Only used while Check the server is Automatic.", "Usado apenas com Verificar o servidor em Automático."),
    (
        "With both off, checking works as Manual (only Sync now checks).",
        "Com ambos desligados, a verificação funciona como Manual (apenas Sincronizar agora).",
    ),
    ("Send while reading", "Enviar durante a leitura"),
    (
        "Sends on a page turn after this time. Closing and sleeping always send.",
        "Envia ao virar de página após este tempo. Fechar e suspender enviam sempre.",
    ),
    ("Only used while Send my position is Automatic.", "Usado apenas com Enviar a minha posição em Automático."),
    ("Turn Wi-Fi on to sync", "Ligar Wi-Fi para sincronizar"),
    (
        "When opening, waking or closing a book, at this battery level or while charging. Sync now always turns Wi-Fi on.",
        "Ao abrir, acordar ou fechar um livro, com esta bateria ou a carregar. Sincronizar agora liga sempre o Wi-Fi.",
    ),
    (
        "Only used with Automatic Wi-Fi (Settings → Wi-Fi & transfer).",
        "Usado apenas com Wi-Fi automático (Definições → Wi-Fi e transferência).",
    ),
    ("open only", "só ao abrir"),
    ("wake only", "só ao acordar"),
    ("checks off", "verificações desligadas"),
    ("no reading send", "sem envio em leitura"),
    ("Wi-Fi never", "Wi-Fi nunca"),
    ("Wi-Fi always", "Wi-Fi sempre"),
    ("Another device", "Outro dispositivo"),
    ("Ahead of this page", "À frente desta página"),
    ("Behind this page", "Atrás desta página"),
    (
        "Couldn't find your KOReader position. Opened at the start.",
        "Não foi possível encontrar a posição do KOReader. Aberto no início.",
    ),
    // v0.4.0: About / System info, RTL page turns, footnotes & hidden sections
    ("About", "Acerca"),
    ("About this Kindle", "Acerca deste Kindle"),
    ("About this Kobo", "Acerca deste Kobo"),
    ("About this Tolino", "Acerca deste Tolino"),
    ("Setup, problem reports and About", "Configuração, relatórios e Acerca"),
    ("Model, memory, storage and CPU", "Modelo, memória, armazenamento e CPU"),
    ("Device, memory, storage and CPU", "Dispositivo, memória, armazenamento e CPU"),
    ("RAM & CPU", "RAM e CPU"),
    ("Device", "Dispositivo"),
    ("DEVICE", "DISPOSITIVO"),
    ("Resources", "Recursos"),
    ("RESOURCES", "RECURSOS"),
    ("Model", "Modelo"),
    ("Uptime", "Tempo ativo"),
    ("RAM free / total", "RAM livre / total"),
    ("Verso RAM used", "RAM do Verso"),
    ("Storage free / total", "Espaço livre / total"),
    ("System CPU", "CPU do sistema"),
    ("Verso CPU", "CPU do Verso"),
    ("Load", "Carga"),
    ("Auto-refresh", "Atualização automática"),
    ("Readings are taken when the page opens.", "As leituras são feitas ao abrir a página."),
    (
        "Re-reads every 3 seconds. The readings include the cost of doing so.",
        "Relê a cada 3 segundos. As leituras incluem esse custo.",
    ),
    ("Refresh system info", "Atualizar info. do sistema"),
    ("Pages", "Páginas"),
    ("Leave notes out of progress", "Excluir notas do progresso"),
    (
        "For books whose notes are marked up; Contents sets it for one book.",
        "Para livros com notas marcadas; o Índice define por livro.",
    ),
    ("Skip hidden sections when turning pages", "Saltar secções ocultas ao virar páginas"),
    (
        "Turns from the main text jump over notes left out of progress.",
        "Virar páginas no texto principal salta as notas excluídas.",
    ),
    ("Count in progress", "Contar no progresso"),
    ("Leave out of progress", "Excluir do progresso"),
    ("notes out of progress", "notas excluídas"),
    ("notes skipped", "notas saltadas"),
    ("skipping hidden sections", "saltar secções ocultas"),
    ("Flip page turns for RTL books", "Inverter viragem em livros RTL"),
    (
        "In Arabic, Hebrew and other right-to-left books, taps, swipes, the page animation, the progress bar and the menu slider run right to left.",
        "Em árabe, hebraico e outros livros da direita para a esquerda, toques, deslizes, animação, barra de progresso e deslizador funcionam da direita para a esquerda.",
    ),
    ("RTL off", "RTL desligado"),
    ("RTL page turns", "viragem RTL"),
    ("book page", "página do livro"),
    ("real pages", "páginas reais"),
    ("page turns", "viragem de páginas"),
    ("turn pages", "virar páginas"),
    ("Back to the Kobo home", "Voltar ao ecrã inicial do Kobo"),
    ("Back to the Tolino home", "Voltar ao ecrã inicial do Tolino"),
    ("To Kobo", "Para o Kobo"),
    ("To Tolino", "Para o Tolino"),
    ("Exit to Kobo", "Sair para o Kobo"),
    ("Exit to Tolino", "Sair para o Tolino"),
];
