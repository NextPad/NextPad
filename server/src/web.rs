//! Editorseite `/p/<padID>`, WebSocket-Upgrade, Export, Statusseite.
use crate::sperre::Sperre;
use crate::texte::{self, Sprache};
use crate::{ids, store::Pad, sync, AppState};
use axum::{
    extract::{ws::WebSocketUpgrade, ConnectInfo, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
};
use serde_json::json;
use std::{collections::HashMap, net::SocketAddr, sync::Arc};

pub const EDITOR_JS: &str = include_str!("../static/editor.js");
pub const EDITOR_CSS: &str = include_str!("../static/editor.css");
pub const ICONS_WOFF: &[u8] = include_bytes!("../static/icons.woff");
pub const FOND_JPG: &[u8] = include_bytes!("../static/fond.jpg");
pub const LOGO_SVG: &str = include_str!("../static/logo.svg");
pub const FAVICON_PNG: &[u8] = include_bytes!("../static/favicon-32.png");
pub const TOUCH_ICON_PNG: &[u8] = include_bytes!("../static/apple-touch-icon.png");
pub const QUICKSAND_TTF: &[u8] = include_bytes!("../static/quicksand.ttf");
pub const ECKIG_CSS: &str = include_str!("../static/eckig.css");
pub const THEMES_CSS: &str = include_str!("../static/themes.css");
/// Webschriften der Themes: im Programm, auf lateinische Zeichen verkleinert, keine fremden Dienste.
/// „NextPad Sans“ ist Liberation Sans 2.1.5 unter eigenem Namen (OFL, reservierter Name).
const WEBFONTS: [(&str, &[u8]); 4] = [
    ("nextpad-sans-400.woff2", include_bytes!("../static/fonts/web/nextpad-sans-400.woff2")),
    ("nextpad-sans-700.woff2", include_bytes!("../static/fonts/web/nextpad-sans-700.woff2")),
    ("nextpad-sans-400i.woff2", include_bytes!("../static/fonts/web/nextpad-sans-400i.woff2")),
    ("lexend.woff2", include_bytes!("../static/fonts/web/lexend.woff2")),
];
/// Inhaltskennung des Bundles für versionierte URLs: Browser-Caches zeigen nach jedem Bau sofort die neue Fassung.
pub fn bundle_version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let mut h: u64 = 1469598103934665603;
        for b in EDITOR_JS.bytes().chain(EDITOR_CSS.bytes()).chain(ECKIG_CSS.bytes()) { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
        format!("{h:016x}")
    })
}

pub const PALETTE: [&str; 16] = [
    "#ffc7c7", "#fff1c7", "#e3ffc7", "#c7ffd5", "#c7ffff", "#c7d5ff", "#e3c7ff", "#ffc7f1",
    "#ffe0c7", "#f5ffc7", "#c7ffe8", "#c7e8ff", "#d5c7ff", "#ffc7e0", "#ededed", "#d2f7a1",
];

pub struct Access {
    pub pad: Pad,
    pub readonly: bool,
    pub author: Option<(String, String)>, // (id, name)
    pub avatar: Option<String>,
    /// true: freies Pad (Gast), Identität über das eigene Autoren-Cookie
    pub free: bool,
    /// zu setzendes Autoren-Cookie (nur bei freien Pads, wenn noch keins vorhanden)
    pub set_cookie: Option<String>,
    /// true: über Moodle (LTI) angemeldet, Name und Bild kommen aus Moodle
    pub login: bool,
}

/// Über Moodle (LTI) angemeldete Person aus dem Anmelde-Cookie.
pub fn login_author(state: &AppState, headers: &HeaderMap) -> Option<crate::store::Author> {
    let now_s = ids::now_ms() / 1000;
    cookie_values(headers, &state.config.login_cookie).into_iter().find_map(|t| state.store.author_by_login(&t, now_s).ok().flatten())
}

/// Ursprünge (Schema und Host) der bekannten Moodle-Instanzen, für Profilbilder in der CSP.
pub(crate) fn moodle_origins(state: &AppState) -> String {
    let urls = state.config.api_key_moodle.iter().flatten().cloned().chain(state.config.lti.iter().map(|p| p.moodle()));
    urls.filter_map(|u| { let (scheme, rest) = u.split_once("://")?; Some(format!("{scheme}://{}", rest.split('/').next()?)) })
        .collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(" ")
}

/// Gastautor aus dem eigenen Cookie (geheimes Token, nicht die öffentliche Autorenkennung).
/// Legt nur bei `create` einen neuen an (Editorseite); sonst ohne Cookie: kein Autor.
/// Gastautor: Kennung, Name, neu zu setzendes Cookie
type Gast = (String, String, Option<String>);

fn guest_author(state: &AppState, headers: &HeaderMap, create: bool) -> Result<Option<Gast>, (StatusCode, &'static str)> {
    let path = if state.config.base_path.is_empty() { "/".to_string() } else { format!("{}/", state.config.base_path) };
    let cookie = |token: &str| format!("{}={}; Path={}; Max-Age=31536000; HttpOnly; Secure; SameSite=Lax", state.config.author_cookie, token, path);
    for v in cookie_values(headers, &state.config.author_cookie) {
        if let Ok(Some(a)) = state.store.author_by_guest_token(&v) { return Ok(Some((a.id, a.name, None))); }
    }
    if !create { return Ok(None); }
    let a = state.store.create_author("Gast", None).map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "zugang.autor_fehler"))?;
    let token = state.store.create_guest_token(&a.id).map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "zugang.autor_fehler"))?;
    Ok(Some((a.id, a.name, Some(cookie(&token)))))
}

/// Zulässige Namen freier Pads: wie Etherpad begrenzt, ohne Steuer- und Trennzeichen.
pub fn valid_free_pad_name(n: &str) -> bool {
    let len = n.chars().count();
    (1..=50).contains(&len) && !n.starts_with("g.") && !n.starts_with("r.") && !n.starts_with(' ') && !n.ends_with(' ')
        && n.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '(' | ')' | ','))
}

pub fn cookie_values(headers: &HeaderMap, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for c in headers.get_all(header::COOKIE) {
        let Ok(s) = c.to_str() else { continue };
        for part in s.split(';') {
            let part = part.trim();
            if let Some(v) = part.strip_prefix(&format!("{name}=")) {
                out.extend(v.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()));
            }
        }
    }
    out
}

/// Prüft Pad, Session und Lesemodus. Fehler: (Status, Schlüssel im Textkatalog).
pub fn check_access(state: &AppState, headers: &HeaderMap, id: &str) -> Result<Access, (StatusCode, &'static str)> { check_access_ext(state, headers, id, false) }

pub fn check_access_ext(state: &AppState, headers: &HeaderMap, id: &str, create_guest: bool) -> Result<Access, (StatusCode, &'static str)> {
    let (pad, readonly) = if id.starts_with("r.") {
        match state.store.pad_by_readonly(id) {
            Ok(Some(p)) => (p, true),
            _ => return Err((StatusCode::NOT_FOUND, "zugang.pad_fehlt")),
        }
    } else {
        match state.store.get_pad(id) {
            Ok(Some(p)) => (p, false),
            _ => return Err((StatusCode::NOT_FOUND, "zugang.pad_fehlt")),
        }
    };
    let Some(group) = pad.group_id.clone() else {
        if state.config.allow_free_pads {
            let access = if let Some(a) = login_author(state, headers) {
                Access { pad, readonly, author: Some((a.id, a.name)), avatar: a.avatar, free: true, set_cookie: None, login: true }
            } else {
                match guest_author(state, headers, create_guest)? {
                    Some((aid, name, set_cookie)) => Access { pad, readonly, author: Some((aid, name)), avatar: None, free: true, set_cookie, login: false },
                    None => Access { pad, readonly: true, author: None, avatar: None, free: true, set_cookie: None, login: false },
                }
            };
            return pw_gate(state, headers, access);
        }
        return Err((StatusCode::FORBIDDEN, "zugang.ohne_gruppe"));
    };
    let now_s = ids::now_ms() / 1000;
    for sid in cookie_values(headers, &state.config.cookie_name) {
        if let Ok(Some(s)) = state.store.get_session(&sid) {
            if s.group_id == group && s.valid_until > now_s {
                let a = state.store.get_author(&s.author_id).ok().flatten();
                let avatar = a.as_ref().and_then(|a| a.avatar.clone());
                let author = a.map(|a| (a.id, a.name));
                return Ok(Access { pad, readonly, author, avatar, free: false, set_cookie: None, login: false });
            }
        }
    }
    Err((StatusCode::FORBIDDEN, "zugang.keine_sitzung"))
}

/// Passwort freier Pads: ohne Freigabe-Cookie kein Zugang, außer für den Besitz.
fn pw_gate(state: &AppState, headers: &HeaderMap, access: Access) -> Result<Access, (StatusCode, &'static str)> {
    match state.store.pw_hash(&access.pad.id) {
        Ok(None) => return Ok(access),
        Ok(Some(_)) => {}
        Err(e) => { tracing::warn!("Passwort lesen: {e}"); return Err((StatusCode::INTERNAL_SERVER_ERROR, "passwort.fehler")); }
    }
    let aid = access.author.as_ref().map(|a| a.0.as_str()).unwrap_or_default();
    if state.store.is_owner(&access.pad.id, aid) { return Ok(access); }
    if pw_tokens(state, headers).iter().any(|t| state.store.unlocked(t, &access.pad.id)) { return Ok(access); }
    Err((StatusCode::FORBIDDEN, "passwort.noetig"))
}

fn pw_cookie(state: &AppState) -> String { format!("{}_pw", state.config.author_cookie) }
/// Freigabe-Tokens aus dem Cookie, durch Punkte getrennt (Kommas sind in Cookie-Werten nicht erlaubt).
fn pw_tokens(state: &AppState, headers: &HeaderMap) -> Vec<String> {
    cookie_values(headers, &pw_cookie(state)).iter().flat_map(|v| v.split('.').map(str::to_string).collect::<Vec<_>>()).filter(|t| !t.is_empty()).collect()
}

/// Basis-Pfad für Seiten ohne Zugriff auf den Zustand (Fehlerseiten); einmal beim Start gesetzt.
pub static BASE_PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Fehlerseite in der Sprache der Anfrage; `schluessel` aus dem Textkatalog.
pub(crate) fn fehler(headers: &HeaderMap, status: StatusCode, schluessel: &'static str) -> Response {
    let sp = Sprache::aus_anfrage(headers);
    error_page(sp, status, texte::t(sp, schluessel))
}

/// Ablehnung als Klartext für Skripte, in der Sprache der Anfrage.
pub(crate) fn abgelehnt(headers: &HeaderMap, status: StatusCode, schluessel: &'static str) -> Response {
    (status, texte::t(Sprache::aus_anfrage(headers), schluessel)).into_response()
}

/// Fehlerseite; `msg` ist schon in der Sprache `sp`.
pub(crate) fn error_page(sp: Sprache, status: StatusCode, msg: &str) -> Response {
    let base = BASE_PATH.get().map(String::as_str).unwrap_or("");
    let title = texte::t(sp, match status.as_u16() { 400 => "fehler.titel.400", 403 => "fehler.titel.403", 404 => "fehler.titel.404", 429 => "fehler.titel.429", _ => "fehler.titel.sonst" });
    let icons = icon_links();
    (status, Html(format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark"><title>{title} · NextPad</title><link rel="stylesheet" href="{base}/static/start.css?v={v}"></head>
<body><main class="doc"><h1>{title}</h1><p class="notice" role="alert">{msg}</p><p><a class="btn btn-secondary" href="{base}/">{start}</a></p></main></body></html>"#, lang = sp.kuerzel(), msg = html_escape::encode_text(msg), start = texte::t(sp, "fehler.zur_startseite"), v = start_version()))).into_response()
}

pub async fn page(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let access = match check_access_ext(&state, &headers, &id, true) {
        Ok(a) => a,
        Err((_, "passwort.noetig")) => return pw_page(&state, &headers, &id, None),
        Err((s, m)) => return fehler(&headers, s, m),
    };
    let sp = Sprache::aus_anfrage(&headers);
    let (aid, mut aname) = access.author.clone().unwrap_or_default();
    // „Gast“ ist nur der gespeicherte Platzhalter; die Oberfläche zeigt ihn in der eigenen Sprache
    if aname == "Gast" { aname.clear(); }
    let color = PALETTE[ids::color_index(&aid, PALETTE.len())];
    let mut owner = false;
    let mut expires = serde_json::Value::Null;
    if access.free {
        let _ = state.store.touch_seen(&access.pad.id, ids::now_ms());
        owner = state.store.is_owner(&access.pad.id, &aid);
        if owner && state.config.retention != crate::retention::Mode::Off {
            if let Ok(Some(r)) = state.store.retention_row(&access.pad.id) { expires = json!(r.delete_after.unwrap_or_else(|| crate::retention::expires(&r, state.config.retention_days * 86_400_000))); }
        }
    }
    let cfg = json!({
        "padId": if access.readonly { id.clone() } else { access.pad.id.clone() },
        "urlId": id,
        "readonly": access.readonly,
        "author": { "id": aid, "name": aname, "color": color, "avatar": access.avatar, "guest": access.author.is_none() },
        "basePath": state.config.base_path,
        "bundle": bundle_version(),
        "palette": PALETTE,
        "free": access.free,
        "pdf": PDF_SATZ,
        "login": access.login,
        "owner": owner,
        "restore": may_restore(&state, &access),
        "expires": expires,
        "passwort": access.free && state.store.pw_hash(&access.pad.id).ok().flatten().is_some(),
        "besitzLink": owner && state.store.owner_link_hash(&access.pad.id).ok().flatten().is_some(),
        "theme": state.config.theme,
        "logo": if theme_rahmen(&state) && has_logo(&state) { serde_json::Value::String(theme_url(&state, "logo.png")) } else { serde_json::Value::Null },
        "logoAlt": crate::look::get(&state).institution(),
        "course": if access.free { None } else { state.store.course_url(&access.pad.id) },
        "lang": sp.kuerzel(),
        "texte": texte::texte_mit(sp, "editor."),
        // die Vorgabe ist die leere Wahl und erscheint nicht doppelt; Wahl nur mit Gestaltungen bzw. mehr als einer Vorlage
        "absender": if gestaltung_waehlbar(&state, &access) { crate::stile::alle().iter().filter(|s| s.id != crate::stile::vorgabe_id()).map(|s| json!({ "id": s.id, "name": s.name(sp) })).collect::<Vec<_>>() } else { vec![] },
        "absenderWahl": state.store.stil(&access.pad.id).filter(|v| v != crate::stile::vorgabe_id() && crate::stile::finde(v).is_some()).unwrap_or_default(),
        "arten": if gestaltung_waehlbar(&state, &access) { vorlagen(sp).into_iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>() } else { vec![] },
        "art": state.store.art(&access.pad.id).filter(|v| art_gueltig(v)).unwrap_or_else(|| "standard".into()),
        "satz": satz_json(&state, &access.pad.id),
        "vorlagen": if access.readonly { vec![] } else { VORLAGEN.iter().map(|v| json!({ "id": v.0, "name": texte::t(sp, v.1), "html": texte::t(sp, v.2) })).collect::<Vec<_>>() },
    });
    let base = &state.config.base_path;
    if let Some(addon) = crate::addons::von_pad(&state, &access.pad.id) {
        if !crate::addons::aktiv(&state, addon) { return crate::addons::nicht_aktiv(addon, &headers); }
        let readonly_id = (!access.readonly).then_some(access.pad.readonly_id.as_str());
        let resp = (addon.seite)(crate::addons::Seite { state: &state, headers: &headers, url_id: &id, pad_id: &access.pad.id, free: access.free, readonly_id, cfg });
        return with_cookie(resp, access.set_cookie.clone());
    }
    let theme_link = if theme_rahmen(&state) { format!(r#"<link rel="stylesheet" href="{}/static/eckig.css?v={}">"#, state.config.base_path, bundle_version()) } else { String::new() };
    let theme_link = theme_link + &marke_link(&state) + &themes_link(&state);
    let body_class = if theme_rahmen(&state) { format!("theme-eckig {}", theme_klasse(&state)).trim_end().to_string() } else { "theme-colibris".to_string() };
    let icons = icon_links();
    let body = format!(
        r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><title>NextPad</title>
<link rel="stylesheet" href="{base}/static/editor.css?v={v}">{theme_link}{look}</head>
<body class="{body_class}"><div id="app"><div id="toolbar" role="toolbar" aria-label="{formatierung}"></div><div id="editorcontainerbox"><div id="editor"></div></div><div id="statusbar"></div></div>
<script type="application/json" id="nextpad-config">{cfg}</script>
<script src="{base}/static/editor.js?v={v}"></script></body></html>"#,
        v = bundle_version(),
        lang = sp.kuerzel(),
        formatierung = texte::t(sp, "editorseite.formatierung"),
        look = look_css(&state),
        cfg = cfg.to_string().replace("</", "<\\/")
    );
    let mut resp = Html(body).into_response();
    let csp = format!("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: {}; connect-src 'self'; object-src 'none'; form-action 'self'; frame-ancestors {}; base-uri 'none'", moodle_origins(&state), state.config.frame_ancestors);
    let h = resp.headers_mut();
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_str(&csp).unwrap_or(HeaderValue::from_static("default-src 'self'")));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Some(c) = &access.set_cookie { if let Ok(v) = HeaderValue::from_str(c) { h.append(header::SET_COOKIE, v); } }
    resp
}

/// Origin-Prüfung gegen Cross-Site-WebSocket-Hijacking: eigener Host oder ausdrücklich erlaubte Origins.
pub fn origin_ok(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else { return true }; // Nicht-Browser-Clients
    let origin = origin.trim_end_matches('/');
    let host = headers.get("x-forwarded-host").or_else(|| headers.get(header::HOST)).and_then(|v| v.to_str().ok()).unwrap_or("");
    let own = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://")).map(|h| h == host).unwrap_or(false);
    own || state.config.allowed_origins.iter().any(|o| o == origin)
}

/// Schließcode für einen Editor, dessen Bündel nicht zu diesem Server gehört. Der Editor hält dann an und bittet um Neuladen.
pub const WS_ANDERES_BUENDEL: u16 = 4409;

pub async fn ws(State(state): State<Arc<AppState>>, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap, upgrade: WebSocketUpgrade) -> Response {
    if !origin_ok(&state, &headers) { return abgelehnt(&headers, StatusCode::FORBIDDEN, "zugang.origin"); }
    let access = match check_access(&state, &headers, &id) {
        Ok(a) => a,
        Err((s, m)) => return abgelehnt(&headers, s, m),
    };
    // Ein Editor aus der Zeit vor einem Update kennt neue Elemente nicht und würde sie beim Schreiben aus dem Pad entfernen.
    // Der Browser sieht den Status einer abgelehnten Anfrage nicht, deshalb erst annehmen und dann mit eigenem Code schließen.
    // Das Zeichenbrett hat ein eigenes Bündel und kennt keine unbekannten Elemente.
    if crate::addons::von_pad(&state, &access.pad.id).is_none() && q.get("v").map(String::as_str) != Some(bundle_version()) {
        return upgrade.on_upgrade(|mut socket| async move {
            let _ = socket.send(axum::extract::ws::Message::Close(Some(axum::extract::ws::CloseFrame { code: WS_ANDERES_BUENDEL, reason: "bundle".into() }))).await;
        });
    }
    let guard = match state.rooms.join(&access.pad.id) {
        Ok(g) => g,
        Err(e) => { tracing::error!("Pad laden: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    };
    let st = state.clone();
    let author = access.author.as_ref().map(|(id, _)| id.clone());
    let readonly = access.readonly || author.is_none();
    upgrade.max_message_size(1 << 20).max_frame_size(1 << 20).on_upgrade(move |socket| sync::run(st, guard, socket, readonly, author))
}

/// Sicherheitskopfzeilen für Exporte und Stände (eigenständige Seiten ohne die CSP des Editors).
fn export_headers(resp: &mut Response) {
    let h = resp.headers_mut();
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; script-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
}

pub async fn export(st: State<Arc<AppState>>, p: Path<(String, String)>, headers: HeaderMap) -> Response {
    let mut r = export_inner(st, p, headers).await;
    export_headers(&mut r);
    r
}

async fn export_inner(State(state): State<Arc<AppState>>, Path((id, format)): Path<(String, String)>, headers: HeaderMap) -> Response {
    let access = match check_access(&state, &headers, &id) {
        Ok(a) => a,
        Err((s, m)) => return fehler(&headers, s, m),
    };
    if let Some(addon) = crate::addons::von_pad(&state, &access.pad.id) {
        if !crate::addons::aktiv(&state, addon) { return crate::addons::nicht_aktiv(addon, &headers); }
        return (addon.export)(&state, &access.pad.id, &format, Sprache::aus_anfrage(&headers));
    }
    let sp = Sprache::aus_anfrage(&headers);
    let toc = texte::t(sp, "export.verzeichnis");
    match format.as_str() {
        "html" => match state.rooms.html_mit(&access.pad.id, toc).await {
            Ok(h) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], h).into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        "txt" => match state.rooms.text_mit(&access.pad.id, toc).await {
            Ok(t) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], t).into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        "md" => match state.rooms.markdown_mit(&access.pad.id, toc).await {
            Ok(t) => ([(header::CONTENT_TYPE, "text/markdown; charset=utf-8"), (header::CONTENT_DISPOSITION, "inline; filename=\"pad.md\"")], t).into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        "docx" => match pad_docx(&state, &access.pad.id, &id, sp).await {
            Ok(bytes) => {
                let name = format!("pad-{}.docx", id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect::<String>());
                ([(header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string()), (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\""))], bytes).into_response()
            }
            Err(e) => { tracing::warn!("Word-Export: {e}"); StatusCode::INTERNAL_SERVER_ERROR.into_response() }
        },
        "pdf" if !PDF_SATZ => fehler(&headers, StatusCode::NOT_FOUND, "export.pdf_nicht_eingebaut"),
        "pdf" => match pad_pdf(&state, &access.pad.id, &id, sp).await {
            Ok(bytes) => {
                let name = format!("pad-{}.pdf", id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect::<String>());
                ([(header::CONTENT_TYPE, "application/pdf".to_string()), (header::CONTENT_DISPOSITION, format!("inline; filename=\"{name}\""))], bytes).into_response()
            }
            Err(e) => { tracing::warn!("PDF-Satz: {e}"); fehler(&headers, StatusCode::INTERNAL_SERVER_ERROR, "export.pdf_fehler") }
        },
        // Druckansicht für den Druckdialog des Browsers
        "print" => match state.rooms.html_mit(&access.pad.id, toc).await {
            Ok(h) => {
                let body = h.split("<body>").nth(1).and_then(|r| r.split("</body>").next()).unwrap_or("").to_string();
                let base = &state.config.base_path;
                let icons = icon_links();
                // Titel wie im Editor-Tab; der Druckdialog schlägt ihn als Dateinamen vor
                let titel = state.rooms.titel(&access.pad.id).await.ok().flatten().unwrap_or_else(|| "Pad".into());
                let titel = html_escape::encode_text(&titel);
                let page = format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<title>{titel}</title>
<link rel="stylesheet" href="{base}/static/editor.css?v={v}"><style>body{{max-width:48em;margin:2em auto;padding:0 1em}} @media print{{ body{{margin:0;max-width:none}} .no-print{{display:none}} span.author{{background:transparent !important}} }}</style></head>
<body class="print-view"><p class="no-print">{hinweis} <a href="{base}/p/{id}">{zurueck}</a></p>
{body}<script src="{base}/static/print.js"></script></body></html>"#, v = bundle_version(), id = html_escape::encode_double_quoted_attribute(&id),
                    lang = sp.kuerzel(), hinweis = texte::t(sp, "export.druck_hinweis"), zurueck = texte::t(sp, "export.zum_pad"));
                ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], page).into_response()
            }
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn snapshots(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let access = match check_access(&state, &headers, &id) {
        Ok(a) => a,
        Err((s, m)) => return abgelehnt(&headers, s, m),
    };
    match state.store.list_snapshots(&access.pad.id) {
        Ok(list) => axum::Json(json!(list.iter().map(|(ts, label)| json!({ "ts": ts, "label": label })).collect::<Vec<_>>())).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn snapshot_html(st: State<Arc<AppState>>, p: Path<(String, i64)>, headers: HeaderMap) -> Response {
    let mut r = snapshot_html_inner(st, p, headers).await;
    export_headers(&mut r);
    r
}

async fn snapshot_html_inner(State(state): State<Arc<AppState>>, Path((id, ts)): Path<(String, i64)>, headers: HeaderMap) -> Response {
    let access = match check_access(&state, &headers, &id) {
        Ok(a) => a,
        Err((s, m)) => return abgelehnt(&headers, s, m),
    };
    match state.store.snapshot_html(&access.pad.id, ts) {
        Ok(Some(h)) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], h).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Absender und Dokumentart wählen darf, wer ein Textpad bearbeitet, wenn das Theme Gestaltungen oder mehr als eine
/// Satzvorlage mitbringt.
fn gestaltung_waehlbar(state: &AppState, access: &Access) -> bool {
    PDF_SATZ && !access.readonly && access.author.is_some() && crate::addons::von_pad(state, &access.pad.id).is_none() && satz_mit_wahl()
}

#[cfg(feature = "pdf")]
fn vorlagen(sp: Sprache) -> Vec<(&'static str, &'static str)> { crate::typeset::vorlagen(sp) }
#[cfg(not(feature = "pdf"))]
fn vorlagen(_sp: Sprache) -> Vec<(&'static str, &'static str)> { Vec::new() }

fn satz_mit_wahl() -> bool { !crate::stile::alle().is_empty() || vorlagen(Sprache::De).len() > 1 }

fn art_gueltig(id: &str) -> bool { vorlagen(Sprache::De).iter().any(|(v, _)| *v == id) }

/// Schrift im Editor: Absender, Dokumentart, Vorgabe und je Absender die Fließtextgruppe.
/// Welche Überschrift welchen Schnitt bekommt, legt das Stylesheet des Themes fest. Auch für Lesende, damit alle
/// dieselbe Schrift sehen; ohne Wahl im Theme `null`.
fn satz_json(state: &AppState, pad: &str) -> serde_json::Value {
    if !satz_mit_wahl() || crate::addons::von_pad(state, pad).is_some() { return serde_json::Value::Null; }
    let alle = crate::stile::alle();
    json!({
        "stil": state.store.stil(pad).filter(|v| crate::stile::finde(v).is_some()).unwrap_or_default(),
        "art": state.store.art(pad).filter(|v| art_gueltig(v)).unwrap_or_else(|| "standard".into()),
        "vorgabe": crate::stile::finde(crate::stile::vorgabe_id()).map(|s| s.id.as_str()).unwrap_or(""),
        "serif": alle.iter().filter(|s| s.fliesstext == crate::stile::Fliesstext::Serif).map(|s| s.id.as_str()).collect::<Vec<_>>(),
    })
}

/// Aktuelle Gestaltung für offene Editoren, die über den Live-Kanal von einer Änderung erfahren haben.
pub async fn get_gestaltung(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let access = match check_access(&state, &headers, &id) { Ok(a) => a, Err((s, m)) => return abgelehnt(&headers, s, m) };
    let mut r = axum::Json(satz_json(&state, &access.pad.id)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// Schnitt der Hausschrift eines Absenders für die Überschriften im Editor, `/theme/stile/<id>.ttf`.
/// Nur Einträge aus `stile.json`, kein freier Dateizugriff.
pub async fn stil_schrift(Path(datei): Path<String>) -> Response {
    let Some(st) = datei.strip_suffix(".ttf").and_then(crate::stile::finde) else { return StatusCode::NOT_FOUND.into_response() };
    match std::fs::read(&st.schrift) {
        Ok(b) => ([(header::CONTENT_TYPE, "font/ttf"), (header::CACHE_CONTROL, "public, max-age=86400")], b).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Gestaltung des Pads setzen: `{"stil": "<absender>"}` und/oder `{"art": "<satzvorlage>"}`,
/// jeweils unabhängig; ein leerer Absender ist die Vorgabe aus `theme.json`, die Dokumentart „standard“ das bisherige PDF.
pub async fn set_gestaltung(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap, axum::Json(b): axum::Json<serde_json::Value>) -> Response {
    if !origin_ok(&state, &headers) || headers.get(header::ORIGIN).is_none() { return StatusCode::FORBIDDEN.into_response(); }
    let access = match check_access(&state, &headers, &id) { Ok(a) => a, Err((s, m)) => return abgelehnt(&headers, s, m) };
    if !gestaltung_waehlbar(&state, &access) { return abgelehnt(&headers, StatusCode::FORBIDDEN, "gestaltung.nicht_erlaubt"); }
    let absender = b.get("stil").map(|v| v.as_str().unwrap_or("\u{0}"));
    let art = b.get("art").map(|v| v.as_str().unwrap_or("\u{0}"));
    if absender.is_none() && art.is_none() { return abgelehnt(&headers, StatusCode::BAD_REQUEST, "gestaltung.unbekannt"); }
    if absender.is_some_and(|w| !w.is_empty() && crate::stile::finde(w).is_none()) || art.is_some_and(|a| !art_gueltig(a)) {
        return abgelehnt(&headers, StatusCode::BAD_REQUEST, "gestaltung.unbekannt");
    }
    let r = absender.map_or(Ok(()), |w| state.store.set_stil(&access.pad.id, (!w.is_empty()).then_some(w)))
        .and_then(|_| art.map_or(Ok(()), |a| state.store.set_art(&access.pad.id, Some(a))));
    if let Err(e) = r { tracing::warn!("Gestaltung setzen: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    tracing::info!("Gestaltung für Pad {}: Absender {}, Art {}", access.pad.id, absender.map(|w| if w.is_empty() { "Vorgabe" } else { w }).unwrap_or("unverändert"), art.unwrap_or("unverändert"));
    axum::Json(json!({ "ok": true, "stil": state.store.stil(&access.pad.id).unwrap_or_default(), "art": state.store.art(&access.pad.id).unwrap_or_else(|| "standard".into()) })).into_response()
}

/// Frühere Stände zurückholen darf, wer das freie Pad besitzt; bei Moodle-Pads, wer moderiert (Lehrende).
fn may_restore(state: &AppState, access: &Access) -> bool {
    let Some((aid, _)) = access.author.as_ref().filter(|_| !access.readonly) else { return false };
    (access.free && state.store.is_owner(&access.pad.id, aid)) || state.store.is_moderator(&access.pad.id, aid)
}

/// Früheren Stand aus der Zeitleiste wiederherstellen: `{"ts": …}` für einen Vollstand, `{"seq": …}` für einen Schritt.
pub async fn restore(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap, axum::Json(body): axum::Json<serde_json::Value>) -> Response {
    if !origin_ok(&state, &headers) || headers.get(header::ORIGIN).is_none() { return StatusCode::FORBIDDEN.into_response(); }
    let access = match check_access(&state, &headers, &id) { Ok(a) => a, Err((s, m)) => return abgelehnt(&headers, s, m) };
    if crate::addons::von_pad(&state, &access.pad.id).is_some() { return abgelehnt(&headers, StatusCode::CONFLICT, "stand.nur_text"); }
    if !may_restore(&state, &access) { return abgelehnt(&headers, StatusCode::FORBIDDEN, "stand.nur_besitz"); }
    let punkt = match (body.get("ts").and_then(|v| v.as_i64()), body.get("seq").and_then(|v| v.as_i64())) {
        (Some(ts), None) => crate::docs::Punkt::Stand(ts),
        (None, Some(seq)) => crate::docs::Punkt::Schritt(seq),
        _ => return abgelehnt(&headers, StatusCode::BAD_REQUEST, "stand.punkt_fehlt"),
    };
    match state.rooms.restore(&access.pad.id, punkt).await {
        Ok(Some(())) => { tracing::info!("Früheren Stand wiederhergestellt: Pad {}", access.pad.id); axum::Json(json!({ "ok": true })).into_response() }
        Ok(None) => abgelehnt(&headers, StatusCode::NOT_FOUND, "stand.fehlt"),
        Err(e) => { tracing::error!("Wiederherstellen: {e}"); StatusCode::INTERNAL_SERVER_ERROR.into_response() }
    }
}

/// Legt ein freies Pad an, höchstens `free_pads_per_hour` je Adresse.
fn create_free_pad(state: &AppState, name: &str, ip: std::net::IpAddr) -> Result<(), (StatusCode, &'static str)> {
    let key = crate::net::rate_key(ip);
    let now = ids::now_ms();
    {
        let mut m = state.free_creations.sperren();
        let list = m.entry(key).or_default();
        list.retain(|t| now - *t < 3_600_000);
        if list.len() as u32 >= state.config.free_pads_per_hour {
            return Err((StatusCode::TOO_MANY_REQUESTS, "frei.zu_viele"));
        }
        list.push(now);
    }
    match state.store.create_pad(name, None) {
        Ok(_) | Err(crate::store::CreatePadError::Exists) => Ok(()),
        Err(_) => Err((StatusCode::INTERNAL_SERVER_ERROR, "frei.anlegen")),
    }
}

fn redirect_to_pad(state: &AppState, name: &str) -> Response {
    let loc = format!("{}/p/{}", state.config.base_path, urlencoding(name));
    (StatusCode::SEE_OTHER, [(header::LOCATION, loc)]).into_response()
}

pub fn urlencoding(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b { b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char), _ => out.push_str(&format!("%{b:02X}")) }
    }
    out
}

/// „Neues Pad“: zufälliger Name wie bei Etherpad.
pub async fn new_pad(State(state): State<Arc<AppState>>, Query(q): Query<HashMap<String, String>>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    if !state.config.allow_free_pads { return fehler(&headers, StatusCode::FORBIDDEN, "frei.aus"); }
    // „vorlage=ideen“ war bis 0.3.3 eine Textvorlage, alte Lesezeichen führen jetzt zur Ideensammlung
    let typ = q.get("typ").map(String::as_str).filter(|t| !t.is_empty()).or(q.get("vorlage").filter(|v| *v == "ideen").map(String::as_str));
    let addon = match typ.map(|t| crate::addons::nach_kennung(t).ok_or(t)) {
        None => None,
        Some(Ok(a)) if crate::addons::aktiv(&state, a) => Some(a),
        Some(Ok(a)) => return crate::addons::nicht_aktiv(a, &headers),
        Some(Err(_)) => return fehler(&headers, StatusCode::NOT_FOUND, "frei.typ_fehlt"),
    };
    let name = ids::random16();
    if let Err((s, m)) = create_free_pad(&state, &name, crate::net::client_ip(&state, &headers, peer)) { return fehler(&headers, s, m); }
    if let Some(a) = addon {
        if let Err(e) = state.store.set_kind(&name, a.art) { tracing::warn!("Pad-Typ: {e}"); }
    } else if let Some(html) = q.get("vorlage").and_then(|v| template(v, Sprache::aus_anfrage(&headers))) {
        if let Err(e) = state.rooms.set_html(&name, html).await { tracing::warn!("Vorlage: {e}"); }
    }
    let cookie = assign_owner(&state, &headers, &name);
    with_cookie(redirect_to_pad(&state, &name), cookie)
}

/// Wer ein freies Pad anlegt, besitzt es: angemeldete Person oder Gast (Gast-Cookie wird hier angelegt).
fn assign_owner(state: &AppState, headers: &HeaderMap, pad: &str) -> Option<String> {
    let (id, cookie) = match login_author(state, headers) {
        Some(a) => (a.id, None),
        None => match guest_author(state, headers, true) { Ok(Some((id, _, c))) => (id, c), _ => return None },
    };
    if let Err(e) = state.store.set_owner(pad, &id) { tracing::warn!("Besitz setzen: {e}"); }
    cookie
}

fn with_cookie(mut resp: Response, cookie: Option<String>) -> Response {
    if let Some(c) = cookie { if let Ok(v) = HeaderValue::from_str(&c) { resp.headers_mut().append(header::SET_COOKIE, v); } }
    resp
}

/// Vorlagen: Kennung, Name und Inhalt. Die Startseite legt damit ein neues Pad an, die Werkzeugleiste fügt sie ein.
const VORLAGEN: [(&str, &str, &str); 2] = [
    ("gruppenarbeit", "start.gruppenarbeit", "vorlage.gruppenarbeit_html"),
    ("protokoll", "start.protokoll", "vorlage.protokoll_html"),
];

fn template(name: &str, sp: Sprache) -> Option<&'static str> {
    VORLAGEN.iter().find(|v| v.0 == name).map(|v| texte::t(sp, v.2))
}

/// „Pad öffnen“: Name aus dem Formular; legt an, wenn es das Pad noch nicht gibt.
pub async fn open_pad(State(state): State<Arc<AppState>>, Query(q): Query<HashMap<String, String>>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap) -> Response {
    if !state.config.allow_free_pads { return fehler(&headers, StatusCode::FORBIDDEN, "frei.aus"); }
    let name = q.get("padname").map(|s| s.trim().to_string()).unwrap_or_default();
    // ohne Namen wie „Neues Pad“: Zufallsname (Weiterleitung, damit Neuladen kein zweites Pad anlegt)
    if name.is_empty() { return (StatusCode::SEE_OTHER, [(header::LOCATION, format!("{}/new", state.config.base_path))]).into_response(); }
    if !valid_free_pad_name(&name) { return fehler(&headers, StatusCode::BAD_REQUEST, "frei.name"); }
    if state.store.get_pad(&name).ok().flatten().is_none() {
        if let Err((s, m)) = create_free_pad(&state, &name, crate::net::client_ip(&state, &headers, peer)) { return fehler(&headers, s, m); }
        let cookie = assign_owner(&state, &headers, &name);
        return with_cookie(redirect_to_pad(&state, &name), cookie);
    }
    redirect_to_pad(&state, &name)
}

/// Eigenen Namen setzen: nur Gäste (Token-Cookie). Namen aus Moodle setzt Moodle.
pub async fn rename_me(State(state): State<Arc<AppState>>, headers: HeaderMap, axum::Json(body): axum::Json<serde_json::Value>) -> Response {
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().chars().filter(|c| !c.is_control()).take(60).collect::<String>();
    if name.is_empty() { return StatusCode::BAD_REQUEST.into_response(); }
    let author = cookie_values(&headers, &state.config.author_cookie).into_iter().find_map(|t| state.store.author_by_guest_token(&t).ok().flatten());
    let Some(a) = author else { return StatusCode::FORBIDDEN.into_response() };
    match state.store.rename_guest(&a.id, &name) { Ok(true) => axum::Json(json!({ "ok": true, "name": name })).into_response(), _ => StatusCode::FORBIDDEN.into_response() }
}

/// Startseite. Mit freien Pads: wie Etherpads Startseite (neues Pad, Pad per Name); sonst nur Hinweis.
pub async fn index(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let sp = Sprache::aus_anfrage(&headers);
    if state.config.allow_free_pads && theme_rahmen(&state) {
        return start_page_rahmen(&state, &headers);
    }
    if state.config.allow_free_pads {
        let base = &state.config.base_path;
        let icons = icon_links();
        let body = format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><meta name="robots" content="noindex"><title>NextPad</title>
<style>@font-face{{font-family:Quicksand;src:url("{base}/static/quicksand.ttf") format("truetype");font-weight:300 700}}
html,body{{height:100%;margin:0}} body{{background:url("{base}/static/fond.jpg") center center no-repeat fixed #64d29b;background-size:cover;font-family:Quicksand,Cantarell,"Open Sans","Helvetica Neue",sans-serif;font-size:16px;line-height:1.43;color:#333;display:flex;align-items:center;justify-content:center}}
#inner{{width:350px;max-width:92vw;text-align:center;color:#fff;background:rgba(58,74,73,.94);padding:28px 24px;border-radius:6px;box-sizing:border-box}}
#button{{display:block;width:100%;height:53px;line-height:53px;font:inherit;font-size:23px;color:#fff;background:#586a69;border:none;border-radius:3px;text-decoration:none;transition:.2s background}} #button:hover{{background:#4a5d5c;cursor:pointer}}
#label{{display:block;margin:18px 0 6px;font-weight:400}}
form.open{{display:flex;flex-wrap:wrap}} #padname{{flex:1 1 220px;height:44px;padding:0 12px;border:none;border-radius:3px 0 0 3px;font:inherit;font-size:16px;color:#4a5d5c;min-width:0}} form.open button{{height:44px;padding:0 14px;border:none;border-radius:0 3px 3px 0;background:#586a69;color:#fff;font:inherit;font-weight:700;cursor:pointer;transition:.2s background}} form.open button:hover{{background:#4a5d5c}}
.account{{margin-top:22px}} .account a.secondary,.account button{{display:inline-block;padding:9px 16px;border:2px solid #fff;border-radius:3px;color:#fff;background:transparent;font:inherit;text-decoration:none;cursor:pointer}} .account .me{{display:flex;align-items:center;gap:10px;justify-content:center}} .account img{{width:32px;height:32px;border-radius:50%}} .account form{{display:inline}} .account p{{margin:0 0 8px}}
p.hint{{font-size:14px;margin:26px 0 0;color:#fff}} p.hint a{{color:#fff}} .sprachwahl a{{display:inline-block;min-width:44px;line-height:44px}} .sprachwahl a[aria-current]{{font-weight:700}} .vh{{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}}</style></head>
<body><div id="wrapper"><main id="inner"><h1 class="vh">NextPad</h1>
<a id="button" href="{base}/new">{neu}</a>
<form class="open" action="{base}/open" method="get"><label id="label" for="padname" style="flex-basis:100%">{oder}</label>
<input type="text" id="padname" name="padname" maxlength="50" autofocus><button type="submit">{ok}</button></form>
{account}<p class="hint">NextPad{site}. {hinweis}</p>
<p class="hint">{wahl}</p>
</main></div>{schmuck}</body></html>"#, schmuck = crate::schmuck::fuer_seite(sp, &state.config.base_path), account = account_block(&state, &headers, false), wahl = sprachwahl(&state, sp, "/"), site = site_suffix(&state), lang = sp.kuerzel(),
            neu = texte::t(sp, "start.c.neues_pad"), oder = texte::t(sp, "start.c.oder_name"), ok = texte::t(sp, "start.c.ok"), hinweis = texte::t(sp, "start.c.hinweis"));
        let mut resp = Html(body).into_response();
        resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return resp;
    }
    let base = &state.config.base_path;
    let (pads, _, _) = state.store.counts().unwrap_or((0, 0, 0));
    let icons = icon_links();
    let body = format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><title>NextPad</title>
<style>body{{font-family:Arial,Helvetica,sans-serif;color:#333;max-width:40em;margin:3em auto;padding:0 1em;line-height:1.5}} h1{{font-size:1.5em;border-bottom:2px solid #333;padding-bottom:.2em}} code{{background:#f3f3f3;padding:0 .3em}}</style></head>
<body><h1>NextPad</h1>
<p>{text}</p>
<p>{instanz}{betrieb}</p>
<p><a href="{base}/status">{status}</a> (JSON)</p>
<p>{rueckmeldung}</p>
<p>{wahl}</p></body></html>"#, lang = sp.kuerzel(), wahl = sprachwahl(&state, sp, "/"), text = texte::t(sp, "start.m.text_html"),
        instanz = texte::tf(sp, "start.m.instanz", &[("version", env!("CARGO_PKG_VERSION")), ("pads", &pads.to_string())]),
        status = texte::t(sp, "start.m.status"), rueckmeldung = texte::t(sp, "start.m.rueckmeldung"),
        betrieb = if state.config.site_name.is_empty() { String::new() } else { format!(" {}", html_escape::encode_text(&texte::tf(sp, "start.m.betrieb", &[("name", &state.config.site_name)]))) });
    let mut resp = Html(body).into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

/// Sprache wählen: `/sprache/en?zurueck=/p/…` merkt die Wahl ein Jahr und führt zurück. Geht ohne
/// Skript; SameSite=None, damit die Wahl auch in der in Moodle eingebetteten Aktivität gilt.
pub async fn sprache(State(state): State<Arc<AppState>>, Path(kuerzel): Path<String>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    let Some(sp) = Some(kuerzel.as_str()).filter(|k| k.len() == 2).and_then(Sprache::aus_kuerzel) else {
        return fehler(&headers, StatusCode::NOT_FOUND, "fehler.seite_fehlt");
    };
    let base = &state.config.base_path;
    let ziel = q.get("zurueck").filter(|z| eigener_pfad(base, z)).cloned().unwrap_or_else(|| format!("{base}/"));
    let path = if base.is_empty() { "/".to_string() } else { format!("{base}/") };
    let cookie = format!("{}={}; Path={path}; Max-Age=31536000; HttpOnly; Secure; SameSite=None", texte::WAHL_COOKIE, sp.kuerzel());
    // über Moodle angemeldet: Wahl auch für die Mail vor dem Löschen merken; nur, wenn der Klick von NextPad selbst
    // kommt (Sec-Fetch-Site), damit eine fremde Seite die gespeicherte Sprache nicht umstellen kann
    let eigen = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()).is_none_or(|v| v == "same-origin" || v == "none");
    if let Some(a) = login_author(&state, &headers).filter(|_| eigen) {
        if let Err(e) = state.store.set_author_sprache(&a.id, sp.kuerzel()) { tracing::warn!("Sprache nicht gespeichert: {e}"); }
    }
    with_cookie((StatusCode::SEE_OTHER, [(header::LOCATION, ziel), (header::CACHE_CONTROL, "no-store".to_string())]).into_response(), Some(cookie))
}

/// Nur Pfade dieses Servers als Rücksprungziel, keine fremden Adressen.
fn eigener_pfad(base: &str, z: &str) -> bool {
    z.starts_with('/') && !z.starts_with("//") && !z.contains('\\') && !z.chars().any(char::is_control)
        && (base.is_empty() || z == base || z.starts_with(&format!("{base}/")) || z.starts_with(&format!("{base}?")))
}

/// Unbekannte Pfade: kurze Seite statt leerer 404.
pub async fn not_found(headers: HeaderMap) -> Response {
    fehler(&headers, StatusCode::NOT_FOUND, "fehler.seite_fehlt")
}

/// Verlauf für die Zeitleiste: Snapshots (Vollstände) und Updates (Schritte) mit Zeit und Autor, Inhalte base64.
pub async fn history(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let access = match check_access(&state, &headers, &id) {
        Ok(a) => a,
        Err((s, m)) => return abgelehnt(&headers, s, m),
    };
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let pad = &access.pad.id;
    if !state.store.flush() { return StatusCode::SERVICE_UNAVAILABLE.into_response(); }
    let (mut snaps, mut ups) = match (state.store.snapshots_all(pad), state.store.updates_all(pad)) {
        (Ok(s), Ok(u)) => (s, u),
        _ => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    // Umfang begrenzen: die letzten 20 Vollstände, Schritte ab dem ältesten davon, höchstens 5000
    if snaps.len() > 20 { snaps.drain(..snaps.len() - 20); }
    if let Some((_, first_seq, _, _)) = snaps.first() { let s0 = *first_seq; ups.retain(|(seq, _, _, _)| *seq > s0); }
    let truncated = ups.len() > 5000;
    if truncated { ups.drain(..ups.len() - 5000); }
    let mut authors: std::collections::BTreeMap<String, serde_json::Value> = Default::default();
    for (_, _, a, _) in &ups {
        if let Some(a) = a {
            if !authors.contains_key(a) {
                let name = state.store.get_author(a).ok().flatten().map(|x| x.name).unwrap_or_default();
                let name = if name == "Gast" { texte::t(Sprache::aus_anfrage(&headers), "editor.gast").to_string() } else { name };
                authors.insert(a.clone(), json!({ "name": name, "color": PALETTE[ids::color_index(a, PALETTE.len())] }));
            }
        }
    }
    let body = json!({
        "snapshots": snaps.iter().map(|(ts, seq, label, st)| json!({ "ts": ts, "seq": seq, "label": label, "state": b64.encode(st) })).collect::<Vec<_>>(),
        "updates": ups.iter().map(|(seq, ts, a, b)| json!({ "seq": seq, "ts": ts, "author": a, "bytes": b64.encode(b) })).collect::<Vec<_>>(),
        "authors": authors,
        "truncated": truncated,
    });
    let mut resp = axum::Json(body).into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

pub async fn static_js() -> Response {
    ([(header::CONTENT_TYPE, "application/javascript; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], EDITOR_JS).into_response()
}
/// Rahmen aus start.css (Startseite, Seiten, Editor mit eckig.css): alle Themes außer colibris.
pub fn theme_rahmen(state: &AppState) -> bool { state.config.theme != "colibris" }
/// Klasse für `<body>`, mit der themes.css die Themes nextpad und rund über den Rahmen legt; leer für eckig und colibris.
pub fn theme_klasse(state: &AppState) -> &'static str {
    match state.config.theme.as_str() { "nextpad" => "theme-nextpad", "rund" => "theme-rund", _ => "" }
}
/// Verweis auf themes.css, nur für nextpad und rund; steht vor den Farben aus dem Erscheinungsbild, damit diese gewinnen.
pub fn themes_link(state: &AppState) -> String {
    if theme_klasse(state).is_empty() { return String::new(); }
    format!(r#"<link rel="stylesheet" href="{}/static/themes.css?v={}">"#, state.config.base_path, start_version())
}
fn theme_file(state: &AppState, name: &str) -> Option<Vec<u8>> {
    std::fs::read(crate::theme::datei(state.config.theme_dir.as_deref(), name)?).ok()
}
/// Logo, Startbild und Hausschrift: Vorgabe aus NEXTPAD_THEME_DIR (nicht im Repo, Marke der Hochschule),
/// Logo und Startbild auch über die Verwaltungsseite (look.rs).
pub fn has_logo(state: &AppState) -> bool { crate::look::has_logo(state) }
fn has_background(state: &AppState) -> bool { crate::look::has_background(state) }
/// Adresse eines Theme-Bilds mit Stand, damit ein neues Bild sofort erscheint.
pub fn theme_url(state: &AppState, file: &str) -> String { format!("{}/theme/{file}?v={}", state.config.base_path, crate::look::get(state).version) }
/// Stilangaben aus dem Erscheinungsbild, nur in den Layouts mit Rahmen.
pub fn look_css(state: &AppState) -> String { if theme_rahmen(state) { crate::look::get(state).css() } else { String::new() } }
/// Admin: über Moodle angemeldet mit Admin-Recht.
pub fn login_admin(state: &AppState, headers: &HeaderMap) -> Option<crate::store::Author> {
    let now_s = ids::now_ms() / 1000;
    cookie_values(headers, &state.config.login_cookie).into_iter()
        .find(|t| state.store.login_is_admin(t, now_s).unwrap_or(false))
        .and_then(|t| state.store.author_by_login(&t, now_s).ok().flatten())
}
/// Einfache Seite im Rahmen der Startseite.
pub fn start_page(state: &AppState, sp: Sprache, wahl: Option<&str>, title: &str, content: &str, scripts: &str) -> Response {
    start_headers(state, Html(rahmen_page(state, sp, wahl, title, "", "", content, scripts)).into_response())
}
pub async fn theme_font(State(state): State<Arc<AppState>>) -> Response {
    match theme_file(&state, &state.config.marke.hausschrift) { Some(b) => ([(header::CONTENT_TYPE, "font/ttf"), (header::CACHE_CONTROL, "public, max-age=86400")], b).into_response(), None => StatusCode::NOT_FOUND.into_response() }
}
pub async fn static_eckig() -> Response { ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], ECKIG_CSS).into_response() }
/// Stylesheet der Marke aus dem Theme-Ordner (`stylesheet` in theme.json), nach dem Grundstil geladen.
/// Fehlt die Datei, bleibt es beim Grundstil. Versionsangabe nach Änderungszeit, damit Änderungen sofort greifen.
fn marke_link(state: &AppState) -> String {
    match marke_css_version(state) {
        Some(v) => format!(r#"<link rel="stylesheet" href="{}/theme/marke.css?v={v}">"#, state.config.base_path),
        None => String::new(),
    }
}
fn marke_css_version(state: &AppState) -> Option<String> {
    let name = state.config.marke.stylesheet.as_deref()?;
    let meta = std::fs::metadata(crate::theme::datei(state.config.theme_dir.as_deref(), name)?).ok()?;
    let secs = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(secs.to_string())
}
pub async fn theme_marke_css(State(state): State<Arc<AppState>>) -> Response {
    match state.config.marke.stylesheet.as_deref().and_then(|n| theme_file(&state, n)) {
        Some(b) => ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=86400")], b).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
pub async fn static_icons() -> Response { ([(header::CONTENT_TYPE, "font/woff"), (header::CACHE_CONTROL, "public, max-age=604800, immutable")], ICONS_WOFF).into_response() }
pub async fn static_fond() -> Response { ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "public, max-age=604800, immutable")], FOND_JPG).into_response() }
/// Zeichen von NextPad: Blase mit Text und Cursor, für Favicon und Kopfzeile.
pub fn icon_links() -> String {
    let base = BASE_PATH.get().map(String::as_str).unwrap_or("");
    format!(r#"<link rel="icon" href="{base}/static/logo.svg" type="image/svg+xml"><link rel="icon" href="{base}/static/favicon-32.png" sizes="32x32" type="image/png"><link rel="apple-touch-icon" href="{base}/static/apple-touch-icon.png">"#)
}
/// Das Zeichen inline, schmückend neben dem Schriftzug; nur wenn das Theme kein eigenes Logo mitbringt.
pub fn logo_mark(class: &str) -> String {
    LOGO_SVG.trim().replacen("<svg ", &format!(r#"<svg class="{class}" aria-hidden="true" focusable="false" "#), 1)
}
pub async fn static_logo() -> Response { ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "public, max-age=604800")], LOGO_SVG).into_response() }
pub async fn static_favicon() -> Response { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=604800")], FAVICON_PNG).into_response() }
pub async fn static_touch_icon() -> Response { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=604800")], TOUCH_ICON_PNG).into_response() }
pub async fn static_themes() -> Response { ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], THEMES_CSS).into_response() }
pub async fn static_webfont(axum::extract::Path(datei): axum::extract::Path<String>) -> Response {
    match WEBFONTS.iter().find(|(n, _)| *n == datei) {
        Some((_, b)) => ([(header::CONTENT_TYPE, "font/woff2"), (header::CACHE_CONTROL, "public, max-age=604800")], *b).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
pub async fn static_quicksand() -> Response { ([(header::CONTENT_TYPE, "font/ttf"), (header::CACHE_CONTROL, "public, max-age=604800, immutable")], QUICKSAND_TTF).into_response() }
pub async fn static_print() -> Response {
    ([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], "window.addEventListener('load', function () { setTimeout(function () { window.print() }, 200) })").into_response()
}
pub async fn static_css() -> Response {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], EDITOR_CSS).into_response()
}

pub async fn status(State(state): State<Arc<AppState>>) -> Response {
    let (pads, groups, authors) = state.store.counts().unwrap_or((0, 0, 0));
    axum::Json(json!({
        "name": "nextpad", "version": env!("CARGO_PKG_VERSION"), "apiVersion": state.config.api_version,
        "pads": pads, "groups": groups, "authors": authors, "loaded": state.rooms.loaded(), "bundle": bundle_version(),
    })).into_response()
}

pub const START_JS: &str = include_str!("../static/start.js");
pub async fn static_start() -> Response { ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], START_JS).into_response() }

/// Anmeldebereich der Startseite: angemeldet (Name, Bild, Abmelden) oder Schaltflächen je Moodle.
/// `zeile`: schmale Zeile unter dem Fotoband der Rahmen-Startseite statt Karte (colibris).
/// Mit Anmeldung folgt darunter „Meine Kurs-Pads“.
fn account_block(state: &AppState, headers: &HeaderMap, zeile: bool) -> String {
    let konto = konto_bereich(state, headers, zeile);
    match login_author(state, headers) {
        Some(a) => konto + &kurs_pads_block(state, &a.id, Sprache::aus_anfrage(headers)),
        None => konto,
    }
}

fn konto_bereich(state: &AppState, headers: &HeaderMap, zeile: bool) -> String {
    let sp = Sprache::aus_anfrage(headers);
    let t = |k| texte::t(sp, k);
    let base = &state.config.base_path;
    if let Some(a) = login_author(state, headers) {
        let img = a.avatar.as_deref().map(|u| format!(r#"<img class="avatar" src="{}" alt="" width="40" height="40">"#, html_escape::encode_double_quoted_attribute(u))).unwrap_or_default();
        if zeile {
            let admin = if login_admin(state, headers).is_some() { format!(r#"<a class="btn btn-secondary btn-block" href="{base}/admin/erscheinungsbild">{}</a>"#, t("konto.erscheinungsbild")) } else { String::new() };
            let wer = texte::tf(sp, "konto.angemeldet_als_html", &[("name", &html_escape::encode_text(&a.name))]);
            return format!(r#"<section class="account-line" aria-label="{anmeldung}"><div class="account-row">{img}<p class="who">{wer}</p>{admin}<form method="post" action="{base}/logout"><button type="submit" class="btn btn-secondary btn-block">{abmelden}</button></form></div></section>"#, anmeldung = t("konto.anmeldung"), abmelden = t("konto.abmelden"));
        }
        return format!(r#"<section class="panel account card" aria-labelledby="h-konto"><h2 id="h-konto">{angemeldet}</h2><div class="me">{img}<div class="who"><strong>{}</strong><span>{info}</span></div><form method="post" action="{base}/logout"><button type="submit" class="btn-link link">{abmelden}</button></form></div></section>"#, html_escape::encode_text(&a.name), angemeldet = t("konto.angemeldet"), info = t("konto.angemeldet_info"), abmelden = t("konto.abmelden"));
    }
    let buttons: String = state.config.lti.iter().filter_map(|p| p.start_url.as_ref().map(|u| (p, u)))
        .map(|(p, u)| format!(r#"<a class="btn btn-secondary btn-block secondary" href="{}">{}<span class="visually-hidden"> {}</span></a>"#, html_escape::encode_double_quoted_attribute(u), html_escape::encode_text(&p.label), t("konto.oeffnet_moodle"))).collect();
    if buttons.is_empty() { return String::new(); }
    if zeile {
        return format!(r#"<section class="account-line" aria-label="{}"><div class="account-row">{buttons}<p class="hint">{}</p></div></section>"#, t("konto.anmeldung"), t("konto.hinweis"));
    }
    format!(r#"<section class="account card" aria-label="{}">{buttons}</section>"#, t("konto.anmeldung"))
}

/// „Meine Kurs-Pads“: Kursaktivitäten mit Lehrrolle, nach Kurs gruppiert, Links in die Lernplattform.
fn kurs_pads_block(state: &AppState, author_id: &str, sp: Sprache) -> String {
    let pads = match state.store.kurs_pads(author_id) {
        Ok(p) if !p.is_empty() => p,
        Ok(_) => return String::new(),
        Err(e) => { tracing::warn!("Kurs-Pads lesen: {e}"); return String::new(); }
    };
    let t = |k| texte::t(sp, k);
    let attr = |s: &str| html_escape::encode_double_quoted_attribute(s).into_owned();
    let text = |s: &str| html_escape::encode_text(s).into_owned();
    let mut gruppen = String::new();
    let mut offen: Option<(String, Option<String>)> = None;
    for p in &pads {
        let schluessel = (p.kurs.clone(), p.kurs_url.clone());
        if offen.as_ref() != Some(&schluessel) {
            if offen.is_some() { gruppen.push_str("</ul></li>"); }
            let name = if p.kurs.is_empty() { t("start.kurspads_ohne_kurs").to_string() } else { text(&p.kurs) };
            let kopf = match &p.kurs_url { Some(u) => format!(r#"<a href="{}">{name}</a>"#, attr(u)), None => name };
            gruppen.push_str(&format!(r#"<li><h3>{kopf}</h3><ul class="kurs-pads-liste">"#));
            offen = Some(schluessel);
        }
        let art = match p.art.as_deref().and_then(crate::addons::nach_art) { Some(a) => t(a.name), None => t("start.kurspads_textpad") };
        let name = if p.aktivitaet.is_empty() { t("start.kurspads_ohne_titel").to_string() } else { text(&p.aktivitaet) };
        gruppen.push_str(&format!(r#"<li><a href="{}">{name}</a> <span class="art">{art}</span></li>"#, attr(&p.aktivitaet_url)));
    }
    gruppen.push_str("</ul></li>");
    format!(r#"<section class="panel card kurs-pads" aria-labelledby="h-kurs-pads"><h2 id="h-kurs-pads">{titel}</h2><p class="hint">{info}</p><ul class="kurs-pads-kurse">{gruppen}</ul></section>"#,
        titel = t("start.kurspads"), info = t("start.kurspads_info"))
}

/// Fußzeile: Hilfe, eingestellte Links (Datenschutz, Impressum …), Einrichtung.
fn footer_links(state: &AppState, sp: Sprache, mit_hilfe: bool) -> String {
    let base = &state.config.base_path;
    let mut out = if mit_hilfe { format!(r#"<a href="{base}/hilfe">{}</a>"#, texte::t(sp, "rahmen.hilfe")) } else { String::new() };
    for (l, u) in &state.config.footer_links {
        out.push_str(&format!(r#"<a href="{}">{}</a>"#, html_escape::encode_double_quoted_attribute(u), html_escape::encode_text(l)));
    }
    out
}

fn start_headers(state: &AppState, mut resp: Response) -> Response {
    let csp = format!("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: {}; font-src 'self'; connect-src 'self'; object-src 'none'; form-action 'self'; frame-ancestors 'self'; base-uri 'none'", moodle_origins(state));
    let h = resp.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&csp) { h.insert(header::CONTENT_SECURITY_POLICY, v); }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    resp
}

/// Betreiberangabe hinter „NextPad“ (NEXTPAD_SITE_NAME), leer ohne Angabe.
fn site_suffix(state: &AppState) -> String {
    let s = &state.config.site_name;
    if s.is_empty() { String::new() } else { format!(" · {}", html_escape::encode_text(s)) }
}

/// Umschalter „DE | EN“; `pfad` (ohne Basis-Pfad) ist die Seite, auf die die Wahl zurückführt.
fn sprachwahl(state: &AppState, sp: Sprache, pfad: &str) -> String {
    let base = &state.config.base_path;
    let zurueck = urlencoding(&format!("{base}{pfad}"));
    let link = |s: Sprache, kurz: &str, name: &str| {
        let aktuell = if s == sp { r#" aria-current="true""# } else { "" };
        format!(r#"<a href="{base}/sprache/{l}?zurueck={zurueck}" lang="{l}" hreflang="{l}" aria-label="{name}"{aktuell}>{kurz}</a>"#, l = s.kuerzel())
    };
    format!(r#"<span class="sprachwahl">{}<span aria-hidden="true">|</span>{}</span>"#, link(Sprache::De, "DE", "Deutsch"), link(Sprache::En, "EN", "English"))
}

/// Seitenrahmen im eingestellten Design; im Design colibris ohne Dachmarke. `wahl`: Pfad für den Sprachumschalter,
/// `None` auf Seiten, die es noch nicht in beiden Sprachen gibt.
pub fn page_frame(state: &AppState, sp: Sprache, wahl: Option<&str>, title: &str, head: &str, content: &str, scripts: &str) -> String {
    if theme_rahmen(state) { return rahmen_page_with(state, sp, wahl, title, head, "", "", content, scripts); }
    let base = &state.config.base_path;
    let icons = icon_links();
    let t = |k| texte::t(sp, k);
    format!(r##"<!doctype html><html lang="{lang}" data-base="{base}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="robots" content="noindex"><meta name="color-scheme" content="light dark"><title>{title}</title>
<link rel="stylesheet" href="{base}/static/start.css?v={v}">{head}</head>
<body class="theme-colibris"><a class="skip-link" href="#inhalt">{zum_inhalt}</a>
<header class="site-header"><a class="brand" href="{base}/">{mark}<strong>NextPad</strong></a><nav aria-label="{service}"><a href="{base}/hilfe">{hilfe}</a>{wahl}</nav></header>
{content}
<footer class="site-footer">{links}<span class="site">NextPad{site}</span></footer>
{scripts}</body></html>"##, v = start_version(), mark = logo_mark("brand-mark"), links = footer_links(state, sp, true), site = site_suffix(state),
        lang = sp.kuerzel(), zum_inhalt = t("rahmen.zum_inhalt"), service = t("rahmen.service"), hilfe = t("rahmen.hilfe"),
        wahl = wahl.map(|p| sprachwahl(state, sp, p)).unwrap_or_default())
}

/// Seitenrahmen der Layouts nextpad, rund und eckig: Kopf mit Dachmarke und Produktname, Fuß mit Hilfe und Pflichtlinks.
#[allow(clippy::too_many_arguments)]
fn rahmen_page(state: &AppState, sp: Sprache, wahl: Option<&str>, title: &str, body_class: &str, style_attr: &str, content: &str, scripts: &str) -> String {
    let scripts = format!("{scripts}{}", crate::schmuck::fuer_seite(sp, &state.config.base_path));
    rahmen_page_with(state, sp, wahl, title, "", body_class, style_attr, content, &scripts)
}

#[allow(clippy::too_many_arguments)]
fn rahmen_page_with(state: &AppState, sp: Sprache, wahl: Option<&str>, title: &str, head: &str, body_class: &str, style_attr: &str, content: &str, scripts: &str) -> String {
    let t = |k| texte::t(sp, k);
    let base = &state.config.base_path;
    let look = crate::look::get(state);
    let (product, tagline, inst) = (html_escape::encode_text(look.product()), html_escape::encode_text(look.tagline(sp)), html_escape::encode_double_quoted_attribute(look.institution()));
    // mit Logo der Einrichtung: Logo als Startseiten-Verweis, Produktname daneben; ohne: NextPad-Zeichen und Name als Verweis
    let brand = if has_logo(state) {
        format!(r#"<a class="brand" href="{base}/" aria-label="{label}"><img class="logo" src="{src}" alt="{inst}"></a><div class="product"><strong>{product}</strong><span>{tagline}</span></div>"#, src = theme_url(state, "logo.png"),
            label = html_escape::encode_double_quoted_attribute(&texte::tf(sp, "rahmen.startseite", &[("produkt", look.product()), ("einrichtung", look.institution())])))
    } else {
        format!(r#"<a class="product product-link" href="{base}/">{mark}<strong>{product}</strong><span>{tagline}</span></a>"#, mark = logo_mark("brand-mark"))
    };
    // Fuß der Einrichtung: nur ein Theme setzt den Text, im Katalog ist er leer. Mit ihm entfällt die Zeile
    // mit Hilfe und Namen, die Hilfe steht im Kopf. Eigene Links aus NEXTPAD_FOOTER_LINKS bleiben.
    let fusszeile = match t("rahmen.fuss_html") {
        "" => format!(r#"{}<span class="site">NextPad{}</span>"#, footer_links(state, sp, true), site_suffix(state)),
        f => format!(r#"<div class="fuss-einrichtung">{f}</div>{}"#, footer_links(state, sp, false)),
    };
    let icons = icon_links();
    format!(r##"<!doctype html><html lang="{lang}" data-base="{base}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="robots" content="noindex"><meta name="color-scheme" content="light dark"><title>{title}</title>
<link rel="stylesheet" href="{base}/static/start.css?v={v}">{themes}<style>@font-face{{font-family:"Hausschrift";src:url("{base}/theme/font.ttf") format("truetype");font-weight:400;font-display:swap}}</style>{css}{head}</head>
<body class="{body_class}"{style_attr}><a class="skip-link" href="#inhalt">{zum_inhalt}</a>
<header class="site-header">{brand}<nav aria-label="{service}"><a href="{base}/hilfe">{hilfe}</a>{wahl}</nav></header>
{content}
<footer class="site-footer">{fusszeile}</footer>
{scripts}</body></html>"##, v = start_version(), css = look.css(), themes = themes_link(state), body_class = format!("{} {body_class}", theme_klasse(state)).trim(), lang = sp.kuerzel(), zum_inhalt = t("rahmen.zum_inhalt"), service = t("rahmen.service"), hilfe = t("rahmen.hilfe"),
        wahl = wahl.map(|p| sprachwahl(state, sp, p)).unwrap_or_default())
}

/// Inhaltskennung von start.css/start.js für versionierte Adressen.
pub fn start_version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let mut h: u64 = 1469598103934665603;
        for b in START_CSS.bytes().chain(START_JS.bytes()).chain(THEMES_CSS.bytes()) { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
        format!("{h:016x}")
    })
}

/// Startseite der Layouts mit Rahmen: Fotoband mit
/// Pad-Namen als einziger Hauptsache, darunter auf ruhiger Fläche neu anlegen, zuletzt geöffnet, Anmeldung, Hinweis.
fn start_page_rahmen(state: &AppState, headers: &HeaderMap) -> Response {
    let sp = Sprache::aus_anfrage(headers);
    let base = &state.config.base_path;
    let account = account_block(state, headers, true);
    let bg = has_background(state);
    let credit = match (bg, crate::look::credit(state)) {
        (true, Some((c, url))) => {
            let c = html_escape::encode_text(&c);
            match &url { Some(u) => format!(r#"<p class="credit"><a href="{}">{c}</a></p>"#, html_escape::encode_double_quoted_attribute(u)), None => format!(r#"<p class="credit"><span>{c}</span></p>"#) }
        }
        _ => String::new(),
    };
    let style_attr = if bg { format!(r#" style="--bg-image:url('{}')""#, theme_url(state, "background.jpg")) } else { String::new() };
    let retention = retention_fact(state, sp);
    let addon_kacheln: String = crate::addons::aktive(state).map(|a| texte::t(sp, a.kachel).replace("{base}", base)).collect::<Vec<_>>().join("\n");
    let t = |k| texte::t(sp, k);
    let content = format!(r##"<div class="stage"><main id="inhalt" class="start" tabindex="-1">
<div class="hero">{credit}</div>
<div class="wrap entry-wrap">
<section class="panel entry" aria-labelledby="h-start">
<h1 id="h-start">{titel}</h1>
<p class="lead">{lead}</p>
<form class="join" action="{base}/open" method="get" novalidate>
<label class="field-label" for="padname">{name_label}</label>
<div class="field-row"><input type="text" id="padname" name="padname" maxlength="50" placeholder="{beispiel}" autocomplete="off" autocapitalize="none" spellcheck="false" enterkeyhint="go" aria-describedby="padname-hint padname-access padname-error"><button class="btn btn-primary" type="submit">{oeffnen}</button></div>
<p class="field-error" id="padname-error" role="alert" hidden></p>
<p class="hint" id="padname-hint">{name_hinweis}</p>
<p class="access" id="padname-access">{kein_passwort}</p>
</form>
<details class="new-pad" open>
<summary>{vorlagen}</summary>
<ul class="templates">
<li><a class="template" data-tint="blue" href="{base}/new?vorlage=gruppenarbeit"><svg class="template-icon" viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false"><path d="M9 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM3 20c0-3.3 2.7-6 6-6s6 2.7 6 6M16 5.2a3 3 0 0 1 0 5.6M18 14.3c1.8.9 3 2.8 3 5.7"/></svg><span class="template-name">{gruppenarbeit}</span><span class="template-desc">{gruppenarbeit_info}</span><svg class="chev" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M9 6l6 6-6 6"/></svg></a></li>
<li><a class="template" data-tint="green" href="{base}/new?vorlage=protokoll"><svg class="template-icon" viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false"><path d="M6 3h12v18H6zM9 8h6M9 12h6M9 16h4"/></svg><span class="template-name">{protokoll}</span><span class="template-desc">{protokoll_info}</span><svg class="chev" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M9 6l6 6-6 6"/></svg></a></li>
{addon_kacheln}
</ul>
</details>
</section>
</div>
<div class="wrap below">
<section class="recent" id="recent" hidden aria-labelledby="recent-h">
<h2 id="recent-h">{zuletzt}</h2>
<ul class="recent-list" id="recentlist"></ul>
<p class="hint">{zuletzt_hinweis} <button type="button" class="btn-link" id="recentclear">{leeren}</button></p>
</section>
{account}
<p class="note">{hinweis}{retention} <a href="{base}/hilfe">{mehr_hilfe}</a></p>
</div>
</main></div>"##, titel = t("start.titel"), lead = t("start.lead"), name_label = t("start.name_label"), beispiel = t("start.name_beispiel"),
        oeffnen = t("start.oeffnen"), name_hinweis = t("start.name_hinweis"), kein_passwort = t("start.kein_passwort"), vorlagen = t("start.vorlagen"),
        gruppenarbeit = t("start.gruppenarbeit"), gruppenarbeit_info = t("start.gruppenarbeit_info"), protokoll = t("start.protokoll"), protokoll_info = t("start.protokoll_info"),
        zuletzt = t("start.zuletzt"), zuletzt_hinweis = t("start.zuletzt_hinweis"), leeren = t("start.liste_leeren"), hinweis = t("start.hinweis"), mehr_hilfe = t("start.mehr_hilfe"));
    let scripts = format!(r#"<script type="application/json" id="start-texte">{json}</script><script src="{base}/static/start.js?v={v}"></script>"#, json = texte::fuer_skript(sp, "startjs."), v = start_version());
    let body_class = if bg { "has-bg" } else { "" };
    start_headers(state, Html(rahmen_page(state, sp, Some("/"), "NextPad", body_class, &style_attr, &content, &scripts)).into_response())
}

/// Tatsächlicher Stand der Löschregel, nicht der geplante (keine Zusagen, die der Server nicht einlöst).
fn retention_fact(state: &AppState, sp: Sprache) -> String {
    match state.config.retention {
        crate::retention::Mode::On => format!(" {}", texte::tf(sp, "start.loeschfrist", &[("tage", &state.config.retention_days.to_string())])),
        _ => String::new(),
    }
}

/// Kurze Hilfe zur Startseite und zum Editor.
pub async fn help(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let sp = Sprache::aus_anfrage(&headers);
    let base = &state.config.base_path;
    let aufbewahrung = match state.config.retention {
        crate::retention::Mode::On => texte::tf(sp, "hilfe.aufbewahrung_an_html", &[("tage", &state.config.retention_days.to_string())]),
        _ => texte::t(sp, "hilfe.aufbewahrung_aus_html").to_string(),
    };
    let addon_hilfe: String = crate::addons::aktive(&state).map(|a| texte::t(sp, a.hilfe)).collect::<Vec<_>>().join("\n");
    // Absender und Dokumentart nur, wenn das Theme etwas zur Wahl stellt
    let gestaltung = if satz_mit_wahl() { texte::t(sp, "hilfe.gestaltung_html") } else { "" };
    let content = texte::tf(sp, "hilfe.seite_html", &[("base", base), ("addon_hilfe", &addon_hilfe), ("aufbewahrung", &aufbewahrung), ("gestaltung", gestaltung)]);
    let titel = format!("NextPad · {}", texte::t(sp, "hilfe.titel"));
    start_headers(&state, Html(rahmen_page(&state, sp, Some("/hilfe"), &titel, "", "", &content, "")).into_response())
}

/// Abmelden per Adresse (GET): nicht sofort abmelden (Vorab-Laden durch Browser), sondern nachfragen.
pub async fn logout_confirm(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let sp = Sprache::aus_anfrage(&headers);
    let base = &state.config.base_path;
    let text = match login_author(&state, &headers) {
        Some(a) => format!(r#"<p>{}</p><form method="post" action="{base}/logout"><button type="submit" class="btn btn-primary">{abmelden}</button></form>"#, texte::tf(sp, "abmelden.angemeldet_html", &[("name", &html_escape::encode_text(&a.name))]), abmelden = texte::t(sp, "konto.abmelden")),
        None => format!("<p>{}</p>", texte::t(sp, "abmelden.niemand")),
    };
    let abmelden = texte::t(sp, "konto.abmelden");
    let content = format!(r#"<main id="inhalt" class="doc" tabindex="-1"><h1>{abmelden}</h1>{text}<p><a href="{base}/">{start}</a></p></main>"#, start = texte::t(sp, "abmelden.zur_startseite"));
    start_headers(&state, Html(rahmen_page(&state, sp, Some("/logout"), &format!("NextPad · {abmelden}"), "", "", &content, "")).into_response())
}

/// Besitzer-Aktionen: nur per POST von der eigenen Seite, nur wer das freie Pad angelegt hat.
fn owner_check(state: &AppState, headers: &HeaderMap, id: &str) -> Result<String, Response> { owner_check_mit(state, headers, id).map(|(p, _)| p) }

/// Wie `owner_check`, dazu die Autorenkennung des Besitzes.
fn owner_check_mit(state: &AppState, headers: &HeaderMap, id: &str) -> Result<(String, String), Response> {
    if !origin_ok(state, headers) || headers.get(header::ORIGIN).is_none() { return Err(StatusCode::FORBIDDEN.into_response()); }
    let access = check_access(state, headers, id).map_err(|(s, m)| abgelehnt(headers, s, m))?;
    let aid = access.author.map(|a| a.0).unwrap_or_default();
    if !access.free || access.readonly || !state.store.is_owner(&access.pad.id, &aid) {
        return Err(abgelehnt(headers, StatusCode::FORBIDDEN, "zugang.nur_besitz"));
    }
    Ok((access.pad.id, aid))
}

/// Eingabe des Passworts für ein geschütztes Pad; `meldung`: Status und Schlüssel im Textkatalog.
fn pw_page(state: &AppState, headers: &HeaderMap, id: &str, meldung: Option<(StatusCode, &'static str)>) -> Response {
    let sp = Sprache::aus_anfrage(headers);
    let base = &state.config.base_path;
    let titel = texte::t(sp, "passwort.titel");
    let (status, meldung) = match meldung {
        Some((s, k)) => (s, format!(r#"<p class="field-error" id="pw-fehler" role="alert">{}</p>"#, texte::t(sp, k))),
        None => (StatusCode::FORBIDDEN, r#"<p class="field-error" id="pw-fehler" role="alert" hidden></p>"#.to_string()),
    };
    let content = format!(r#"<main id="inhalt" class="doc" tabindex="-1"><h1>{titel}</h1><p>{text}</p>
<form method="post" action="{base}/p/{pid}/entsperren">
<label class="field-label" for="passwort">{label}</label>
<div class="field-row"><input type="password" id="passwort" name="passwort" maxlength="{max}" autocomplete="current-password" required autofocus aria-describedby="pw-fehler"><button class="btn btn-primary" type="submit">{oeffnen}</button></div>
{meldung}</form>
<p><a href="{base}/">{start}</a></p></main>"#,
        text = texte::t(sp, "passwort.text"), label = texte::t(sp, "passwort.label"), oeffnen = texte::t(sp, "passwort.oeffnen"),
        start = texte::t(sp, "fehler.zur_startseite"), max = crate::passwort::MAX, pid = urlencode(id));
    let mut r = start_page(state, sp, None, &format!("NextPad · {titel}"), &content, "");
    *r.status_mut() = status;
    r
}

/// Prozentkodierung für einen Pfadabschnitt (Leerzeichen als %20, nicht als +).
fn urlencode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Passwort eingeben: richtig gibt ein Freigabe-Cookie (30 Tage) und führt ins Pad.
pub async fn unlock(State(state): State<Arc<AppState>>, Path(id): Path<String>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap, axum::Form(f): axum::Form<HashMap<String, String>>) -> Response {
    if !origin_ok(&state, &headers) { return abgelehnt(&headers, StatusCode::FORBIDDEN, "zugang.origin"); }
    let pad = if id.starts_with("r.") { state.store.pad_by_readonly(&id) } else { state.store.get_pad(&id) };
    let Ok(Some(pad)) = pad else { return fehler(&headers, StatusCode::NOT_FOUND, "zugang.pad_fehlt") };
    let base = &state.config.base_path;
    let ziel = format!("{base}/p/{}", urlencode(&id));
    let hash = match state.store.pw_hash(&pad.id) {
        Ok(Some(h)) => h,
        Ok(None) => return axum::response::Redirect::to(&ziel).into_response(),
        Err(e) => { tracing::warn!("Passwort lesen: {e}"); return fehler(&headers, StatusCode::INTERNAL_SERVER_ERROR, "passwort.fehler"); }
    };
    let netz = crate::net::rate_key(crate::net::client_ip(&state, &headers, peer));
    let Some(warten) = crate::passwort::versuch(&pad.id, &netz, ids::now_ms()) else {
        return pw_page(&state, &headers, &id, Some((StatusCode::TOO_MANY_REQUESTS, "passwort.zu_viele")));
    };
    if warten > 0 { tokio::time::sleep(std::time::Duration::from_millis(warten)).await; }
    let pw = f.get("passwort").cloned().unwrap_or_default();
    // zu lange Eingaben gar nicht erst durch Argon2 schicken
    if !crate::passwort::zulaessig(&pw) || !crate::passwort::pruefen(pw, hash).await {
        return pw_page(&state, &headers, &id, Some((StatusCode::FORBIDDEN, "passwort.falsch")));
    }
    crate::passwort::erfolg(&pad.id, &netz);
    let token = match state.store.create_unlock(&pad.id) { Ok(t) => t, Err(e) => { tracing::warn!("Freigabe: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); } };
    // bisherige Freigaben anderer Pads behalten, die neueste vorn, höchstens 20
    let mut alle = vec![token];
    alle.extend(pw_tokens(&state, &headers).into_iter().take(19));
    let path = if base.is_empty() { "/".to_string() } else { format!("{base}/") };
    let cookie = format!("{}={}; Path={path}; Max-Age=2592000; HttpOnly; Secure; SameSite=Lax", pw_cookie(&state), alle.join("."));
    with_cookie(axum::response::Redirect::to(&ziel).into_response(), Some(cookie))
}

/// Besitzer setzt, ändert oder entfernt (leeres Passwort) das Passwort. Laufende Verbindungen werden getrennt.
pub async fn set_password(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap, axum::Json(b): axum::Json<serde_json::Value>) -> Response {
    let pad = match owner_check(&state, &headers, &id) { Ok(p) => p, Err(r) => return r };
    let pw = b.get("passwort").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let hash = if pw.is_empty() { None } else {
        if !crate::passwort::zulaessig(&pw) { return abgelehnt(&headers, StatusCode::BAD_REQUEST, "passwort.laenge"); }
        if crate::passwort::trivial(&pw, &id) { return abgelehnt(&headers, StatusCode::UNPROCESSABLE_ENTITY, "passwort.trivial"); }
        match crate::passwort::hash(pw).await {
            Ok(h) => Some(h),
            Err(e) => { tracing::warn!("Passwort-Hash: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
        }
    };
    if let Err(e) = state.store.set_pw_hash(&pad, hash.as_deref()) { tracing::warn!("Passwort setzen: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    state.rooms.disconnect(&pad);
    tracing::info!("Passwort eines freien Pads {}", if hash.is_some() { "gesetzt" } else { "entfernt" });
    axum::Json(json!({ "ok": true, "passwort": hash.is_some() })).into_response()
}

/// Besitz-Link: `{"widerrufen": true}` entfernt ihn, sonst entsteht ein neuer. Das Geheimnis geht
/// nur in dieser Antwort hinaus; gespeichert wird der Argon2id-Hash.
pub async fn set_owner_link(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap, axum::Json(b): axum::Json<serde_json::Value>) -> Response {
    let (pad, aid) = match owner_check_mit(&state, &headers, &id) { Ok(p) => p, Err(r) => return r };
    let geheimnis = (!b.get("widerrufen").and_then(|v| v.as_bool()).unwrap_or(false)).then(|| format!("{}{}", ids::random16(), ids::random16()));
    let hash = match &geheimnis {
        None => None,
        Some(g) => match crate::passwort::hash(g.clone()).await {
            Ok(h) => Some(h),
            Err(e) => { tracing::warn!("Besitz-Link: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
        },
    };
    if let Err(e) = state.store.set_owner_link(&pad, hash.as_deref(), &aid) { tracing::warn!("Besitz-Link: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    axum::Json(json!({ "ok": true, "geheimnis": geheimnis })).into_response()
}

/// Seite des Besitz-Links. Das Geheimnis steht im Fragment (nie in Logs von Proxys); start.js legt es
/// ins Formular, abgeschickt wird es erst auf Knopfdruck.
fn besitz_page(state: &AppState, headers: &HeaderMap, id: &str, meldung: Option<(StatusCode, &'static str)>) -> Response {
    let sp = Sprache::aus_anfrage(headers);
    let base = &state.config.base_path;
    let titel = texte::t(sp, "besitz.titel");
    let (status, meldung) = match meldung {
        Some((s, k)) => (s, format!(r#"<p class="field-error" id="besitz-fehler" role="alert">{}</p>"#, texte::t(sp, k))),
        None => (StatusCode::OK, String::new()),
    };
    let content = format!(r#"<main id="inhalt" class="doc" tabindex="-1"><h1>{titel}</h1><p>{text}</p>
<form method="post" action="{base}/p/{pid}/besitz"><input type="hidden" id="besitz-geheimnis" name="geheimnis" value="">
<button class="btn btn-primary" type="submit">{knopf}</button></form>
{meldung}<p><a href="{base}/">{start}</a></p></main>"#,
        text = texte::t(sp, "besitz.text"), knopf = texte::t(sp, "besitz.uebernehmen"), start = texte::t(sp, "fehler.zur_startseite"), pid = urlencode(id));
    let scripts = format!(r#"<script src="{base}/static/start.js?v={v}"></script>"#, v = start_version());
    let mut r = start_page(state, sp, None, &format!("NextPad · {titel}"), &content, &scripts);
    *r.status_mut() = status;
    r
}

fn freies_pad(state: &AppState, id: &str) -> Option<crate::store::Pad> {
    state.store.get_pad(id).ok().flatten().filter(|p| p.group_id.is_none() && state.config.allow_free_pads)
}

pub async fn owner_link_page(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if freies_pad(&state, &id).is_none() { return fehler(&headers, StatusCode::NOT_FOUND, "zugang.pad_fehlt"); }
    besitz_page(&state, &headers, &id, None)
}

/// Besitz-Link einlösen: Dieser Browser wird zusätzlich Besitz, der bisherige behält ihn.
pub async fn claim_owner(State(state): State<Arc<AppState>>, Path(id): Path<String>, ConnectInfo(peer): ConnectInfo<SocketAddr>, headers: HeaderMap, axum::Form(f): axum::Form<HashMap<String, String>>) -> Response {
    if !origin_ok(&state, &headers) { return abgelehnt(&headers, StatusCode::FORBIDDEN, "zugang.origin"); }
    let Some(pad) = freies_pad(&state, &id) else { return fehler(&headers, StatusCode::NOT_FOUND, "zugang.pad_fehlt") };
    let hash = match state.store.owner_link_hash(&pad.id) {
        Ok(Some(h)) => h,
        Ok(None) => return besitz_page(&state, &headers, &id, Some((StatusCode::FORBIDDEN, "besitz.ungueltig"))),
        Err(e) => { tracing::warn!("Besitz-Link lesen: {e}"); return fehler(&headers, StatusCode::INTERNAL_SERVER_ERROR, "passwort.fehler"); }
    };
    let netz = crate::net::rate_key(crate::net::client_ip(&state, &headers, peer));
    let Some(warten) = crate::passwort::versuch(&format!("besitz:{}", pad.id), &netz, ids::now_ms()) else {
        return besitz_page(&state, &headers, &id, Some((StatusCode::TOO_MANY_REQUESTS, "passwort.zu_viele")));
    };
    if warten > 0 { tokio::time::sleep(std::time::Duration::from_millis(warten)).await; }
    let g = f.get("geheimnis").cloned().unwrap_or_default();
    if g.len() != 32 || !crate::passwort::pruefen(g, hash).await {
        return besitz_page(&state, &headers, &id, Some((StatusCode::FORBIDDEN, "besitz.ungueltig")));
    }
    crate::passwort::erfolg(&format!("besitz:{}", pad.id), &netz);
    let (aid, set_cookie) = if let Some(a) = login_author(&state, &headers) { (a.id, None) } else {
        match guest_author(&state, &headers, true) {
            Ok(Some((aid, _, c))) => (aid, c),
            Ok(None) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            Err((s, m)) => return fehler(&headers, s, m),
        }
    };
    if let Err(e) = state.store.add_owner(&pad.id, &aid) { tracing::warn!("Besitz hinzufügen: {e}"); return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    tracing::info!("Besitz-Link eines freien Pads eingelöst");
    with_cookie(axum::response::Redirect::to(&format!("{}/p/{}", state.config.base_path, urlencode(&id))).into_response(), set_cookie)
}

/// Besitzer verlängert die Aufbewahrung um ein Jahr.
pub async fn extend_owner(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let pad = match owner_check(&state, &headers, &id) { Ok(p) => p, Err(r) => return r };
    match crate::retention::extend(&state, &pad) {
        Ok(until) => axum::Json(json!({ "ok": true, "until": until })).into_response(),
        Err(e) => { tracing::warn!("Verlängern: {e}"); StatusCode::INTERNAL_SERVER_ERROR.into_response() }
    }
}

/// Besitzer löscht das Pad sofort.
pub async fn delete_owner(State(state): State<Arc<AppState>>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let pad = match owner_check(&state, &headers, &id) { Ok(p) => p, Err(r) => return r };
    state.rooms.evict(&pad);
    match state.store.delete_pad(&pad) {
        Ok(_) => { tracing::info!("Pad durch Besitzer gelöscht"); axum::Json(json!({ "ok": true })).into_response() }
        Err(e) => { tracing::warn!("Löschen: {e}"); StatusCode::INTERNAL_SERVER_ERROR.into_response() }
    }
}

/// Link aus der Ankündigungsmail: erst bestätigen (Mailprogramme rufen Links teils selbst ab).
pub async fn extend_page(State(state): State<Arc<AppState>>, Query(q): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    let base = &state.config.base_path;
    let t = q.get("t").cloned().unwrap_or_default();
    if t.len() != 48 || !t.chars().all(|c| c.is_ascii_alphanumeric()) || state.store.pad_by_extend_token(&t).ok().flatten().is_none() {
        return start_headers(&state, fehler(&headers, StatusCode::NOT_FOUND, "verlaengern.link_abgelaufen"));
    }
    let sp = Sprache::aus_anfrage(&headers);
    let icons = icon_links();
    let body = format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><title>NextPad · {titel}</title>
<style>body{{font-family:Arial,sans-serif;max-width:32em;margin:0 auto;padding:32px 16px;line-height:1.5}} button{{min-height:48px;padding:0 20px;background:#262626;color:#fff;border:0;font:inherit;font-weight:700;cursor:pointer}} h1{{font-size:24px;border-bottom:2px solid #333;padding-bottom:6px}}</style></head>
<body><h1>{titel}</h1><p>{text}</p><form method="post" action="{base}/verlaengern"><input type="hidden" name="t" value="{t}"><button type="submit">{knopf}</button></form></body></html>"#,
        lang = sp.kuerzel(), titel = texte::t(sp, "verlaengern.titel"), text = texte::t(sp, "verlaengern.text"), knopf = texte::t(sp, "verlaengern.knopf"));
    start_headers(&state, Html(body).into_response())
}

pub async fn extend_by_token(State(state): State<Arc<AppState>>, headers: HeaderMap, axum::Form(f): axum::Form<HashMap<String, String>>) -> Response {
    let t = f.get("t").cloned().unwrap_or_default();
    let pad = if t.len() == 48 && t.chars().all(|c| c.is_ascii_alphanumeric()) { state.store.pad_by_extend_token(&t).ok().flatten() } else { None };
    let Some(pad) = pad else { return start_headers(&state, fehler(&headers, StatusCode::NOT_FOUND, "verlaengern.link_ungueltig")) };
    match crate::retention::extend(&state, &pad) {
        Ok(until) => {
            let base = &state.config.base_path;
            let sp = Sprache::aus_anfrage(&headers);
            let icons = icon_links();
            let body = format!(r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8">{icons}<meta name="viewport" content="width=device-width, initial-scale=1"><title>NextPad · {fertig}</title><style>body{{font-family:Arial,sans-serif;max-width:32em;margin:0 auto;padding:32px 16px;line-height:1.5}}</style></head>
<body><h1>{fertig}</h1><p>{bis}</p><p><a href="{base}/p/{}">{zum_pad}</a></p></body></html>"#, urlencoding(&pad),
                lang = sp.kuerzel(), fertig = texte::t(sp, "verlaengern.fertig"), zum_pad = texte::t(sp, "verlaengern.zum_pad"),
                bis = texte::tf(sp, "verlaengern.bis", &[("datum", &crate::pdf::datum(sp, until))]));
            start_headers(&state, Html(body).into_response())
        }
        Err(_) => start_headers(&state, fehler(&headers, StatusCode::INTERNAL_SERVER_ERROR, "verlaengern.fehler")),
    }
}


/// Mit PDF-Satz gebaut (Feature `pdf`); ohne bietet der Editor keinen PDF-Export an.
pub const PDF_SATZ: bool = cfg!(feature = "pdf");

/// PDF eines Pads im eingestellten Design (Typst), Rückfall auf das schlichte PDF.
#[cfg(feature = "pdf")]
pub async fn pad_pdf(state: &Arc<AppState>, pad_id: &str, shown_id: &str, sp: Sprache) -> anyhow::Result<Vec<u8>> {
    let body = state.rooms.typst_mit(pad_id, texte::t(sp, "export.verzeichnis")).await?;
    let md = state.rooms.markdown(pad_id).await?;
    let title = md.lines().map(|l| l.trim_start_matches('#').trim()).find(|l| !l.is_empty()).unwrap_or(shown_id).chars().take(80).collect::<String>();
    let title = html_escape::decode_html_entities(&title).to_string();
    let datum = crate::pdf::datum(sp, ids::now_ms());
    let header = texte::tf(sp, "export.pdf_kopf", &[("datum", &datum)]);
    let footer = format!("Pad {shown_id}");
    let st = state.clone();
    let pad = pad_id.to_string();
    let res = tokio::task::spawn_blocking(move || {
        let look = crate::look::get(&st);
        let accent = look.palette().accent;
        // Schriften und Logo aus dem Theme-Ordner nur bei einem Theme aus theme.json;
        // die eingebauten tragen nur Logo und Akzent, die die Einrichtung selbst hinterlegt hat
        let marke = !st.config.marke.name.is_empty();
        // Absender und Dokumentart am Pad; Dokumentart ist die Kennung einer Satzvorlage
        let art = st.store.art(&pad).unwrap_or_else(|| "standard".into());
        let absender = crate::stile::fuer(st.store.stil(&pad).as_deref());
        let logo = if marke { crate::look::logo(&st) } else { crate::look::own_logo(&st) };
        let o = crate::typeset::Options {
            hausschrift: st.config.marke.hausschrift_familie.as_deref().filter(|_| marke), rahmen: theme_rahmen(&st),
            theme_dir: if marke { st.config.theme_dir.as_deref() } else { None }, logo, accent: &accent, product: look.product(),
            header: &header, footer: &footer, title: &title, datum: &datum, sprache: sp, vorlage: &art, schriften: &st.config.marke.schriften, absender,
        };
        crate::typeset::pdf(&o, &body)
    }).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    match res {
        Ok(b) => Ok(b),
        Err(e) => { tracing::warn!("Typst-Satz gescheitert, schlichtes PDF: {e}"); Ok(crate::pdf::from_markdown(&format!("NextPad · Pad {shown_id}"), &md, sp)) }
    }
}

/// Ohne PDF-Satz: schlichtes PDF, gebraucht für den Anhang der Mail vor dem Löschen.
#[cfg(not(feature = "pdf"))]
pub async fn pad_pdf(state: &Arc<AppState>, pad_id: &str, shown_id: &str, sp: Sprache) -> anyhow::Result<Vec<u8>> {
    let md = state.rooms.markdown(pad_id).await?;
    Ok(crate::pdf::from_markdown(&format!("NextPad · Pad {shown_id}"), &md, sp))
}

/// Word-Export (.docx) eines Pads im Design des Themes; neutral ohne Theme.
pub async fn pad_docx(state: &Arc<AppState>, pad_id: &str, shown_id: &str, sp: Sprache) -> anyhow::Result<Vec<u8>> {
    let md = state.rooms.markdown_mit(pad_id, texte::t(sp, "export.verzeichnis")).await?;
    let title = md.lines().map(|l| l.trim_start_matches('#').trim()).find(|l| !l.is_empty()).unwrap_or(shown_id).chars().take(80).collect::<String>();
    let title = html_escape::decode_html_entities(&title).to_string();
    let st = state.clone();
    tokio::task::spawn_blocking(move || {
        let look = crate::look::get(&st);
        let accent = look.palette().accent;
        let marke = !st.config.marke.name.is_empty();
        let logo = if marke { crate::look::logo(&st).map(|(b, _)| b) } else { None };
        let schrift = st.config.marke.word.schrift.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Arial".into());
        let ueberschrift = st.config.marke.word.ueberschrift.clone().filter(|s| !s.trim().is_empty()).or_else(|| st.config.marke.hausschrift_familie.clone()).unwrap_or_default();
        let masthead = marke && st.config.marke.word.masthead;
        let stil = crate::docx::Stil { schrift, ueberschrift, akzent: Some(accent), logo, masthead, titel: title };
        Ok(crate::docx::aus_markdown(&md, &stil))
    }).await.map_err(|e| anyhow::anyhow!("{e}"))?
}

pub const START_CSS: &str = include_str!("../static/start.css");
pub async fn static_start_css() -> Response { ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], START_CSS).into_response() }

#[cfg(test)]
mod tests {
    use super::{eigener_pfad, ECKIG_CSS};

    /// Der Grundstil im Repo trägt keine Hausschrift; Markenfarben im ganzen Stand findet die Exportprüfung.
    #[test]
    fn grundstil_ohne_hausschrift() {
        assert!(!ECKIG_CSS.contains("Arial"), "Hausschrift im öffentlichen Grundstil");
    }

    #[test]
    fn ruecksprung_nur_auf_eigene_pfade() {
        assert!(eigener_pfad("", "/p/abc?x=1"));
        assert!(eigener_pfad("/np", "/np/p/abc"));
        assert!(eigener_pfad("/np", "/np"));
        for z in ["https://evil.example/", "//evil.example/", "/\\evil.example", "p/abc", "/p/a\nb", ""] { assert!(!eigener_pfad("", z), "{z:?}"); }
        assert!(!eigener_pfad("/np", "/npx/p/abc"));
        assert!(!eigener_pfad("/np", "/p/abc"));
    }
}
