//! Saisonschmuck der Startseiten: Schnee im Advent, Feuerwerk zum Jahreswechsel.
//! Nur CSS, kein Schmuck im Editor und in den Addons.
use crate::texte::{self, Sprache};
use axum::{http::header, response::{IntoResponse, Response}};

const GEMEINSAM_CSS: &str = include_str!("../static/schmuck/gemeinsam.css");
const SCHNEE_CSS: &str = include_str!("../static/schmuck/schnee.css");
const FEUERWERK_CSS: &str = include_str!("../static/schmuck/feuerwerk.css");
const SCHMUCK_JS: &str = include_str!("../static/schmuck/schmuck.js");

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Art {
    Schnee,
    Feuerwerk,
}

// Kalenderrechnung nach Howard Hinnant (days_from_civil), Gegenstück zu `pdf::ymd`.
fn tage(jahr: i64, monat: i64, tag: i64) -> i64 {
    let j = if monat <= 2 { jahr - 1 } else { jahr };
    let era = j.div_euclid(400);
    let yoe = j - era * 400;
    let doy = (153 * ((monat + 9) % 12) + 2) / 5 + tag - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Schnee vom ersten Advent bis einschließlich 26.12., Feuerwerk an Silvester und Neujahr.
pub fn nach_kalender(utc_ms: i64) -> Option<Art> {
    // Mitteleuropäische Zeit. Alle Zeiträume liegen im Winter, die Sommerzeit spielt keine Rolle.
    let (jahr, monat, tag) = crate::pdf::ymd(utc_ms + 3_600_000);
    // Der erste Advent ist der Sonntag vom 27.11. bis 3.12. Der 1.1.1970 war ein Donnerstag.
    let dritter = tage(jahr, 12, 3);
    let erster_advent = dritter - (dritter + 4).rem_euclid(7);
    let heute = tage(jahr, monat, tag);
    match (monat, tag) {
        (12, 31) | (1, 1) => Some(Art::Feuerwerk),
        _ if heute >= erster_advent && heute <= tage(jahr, 12, 26) => Some(Art::Schnee),
        _ => None,
    }
}

/// Das Jahr, das das Feuerwerk feiert: an Silvester das kommende, an Neujahr das gerade begonnene.
/// Ab Juli gilt schon das nächste, damit die Vorschau mit `feuerwerk` stimmt.
fn neues_jahr(utc_ms: i64) -> i64 {
    let (jahr, monat, _) = crate::pdf::ymd(utc_ms + 3_600_000);
    jahr + i64::from(monat >= 7)
}

/// `NEXTPAD_SCHMUCK`: `kalender` schmückt nach Datum, `schnee` und `feuerwerk` zeigen den Schmuck sofort.
/// Ohne Angabe und mit jedem anderen Wert bleibt die Seite ohne Schmuck.
fn wahl(wert: Option<&str>, utc_ms: i64) -> Option<Art> {
    match wert {
        Some("kalender") => nach_kalender(utc_ms),
        Some("schnee") => Some(Art::Schnee),
        Some("feuerwerk") => Some(Art::Feuerwerk),
        _ => None,
    }
}

fn html(art: Art, sp: Sprache, base: &str, jahr: i64) -> String {
    let (css, teile, schalter) = match art {
        Art::Schnee => (SCHNEE_CSS, ["❄", "❅", "❆"].iter().cycle().take(16).map(|z| format!("<span>{z}</span>")).collect::<String>(), "schmuck.schnee_aus"),
        Art::Feuerwerk => (FEUERWERK_CSS, format!("{}<b>{jahr}</b>", "<i></i>".repeat(6)), "schmuck.feuerwerk_aus"),
    };
    // Das Skript liegt wegen `script-src 'self'` in einer eigenen Datei.
    format!(r#"<style>{GEMEINSAM_CSS}{css}</style><div class="np-schmuck-rahmen"><label class="np-schmuck-schalter"><input type="checkbox" id="np-schmuck-aus"> {schalter}</label><div class="np-schmuck" aria-hidden="true">{teile}</div></div><script src="{base}/static/schmuck.js?v={v}"></script>"#,
        schalter = texte::t(sp, schalter), v = env!("CARGO_PKG_VERSION"))
}

/// Schmuck für das Seitenende, leer außerhalb der Zeiträume und ohne Einstellung.
pub fn fuer_seite(sp: Sprache, base: &str) -> String {
    let jetzt = crate::ids::now_ms();
    wahl(crate::config::var("SCHMUCK").as_deref(), jetzt).map(|art| html(art, sp, base, neues_jahr(jetzt))).unwrap_or_default()
}

pub async fn skript() -> Response {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=86400")], SCHMUCK_JS).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(jahr: i64, monat: i64, tag: i64, stunde: i64, minute: i64) -> i64 {
        (tage(jahr, monat, tag) * 86_400 + stunde * 3600 + minute * 60) * 1000
    }

    #[test]
    fn schmuck_nach_kalender() {
        assert_eq!(nach_kalender(ms(2026, 11, 28, 22, 59)), None, "Samstag vor dem ersten Advent");
        assert_eq!(nach_kalender(ms(2026, 11, 28, 23, 0)), Some(Art::Schnee), "erster Advent 2026 ab Mitternacht MEZ");
        assert_eq!(nach_kalender(ms(2026, 12, 26, 22, 59)), Some(Art::Schnee));
        assert_eq!(nach_kalender(ms(2026, 12, 26, 23, 0)), None, "ab dem 27.12. kein Schnee");
        assert_eq!(nach_kalender(ms(2026, 12, 30, 23, 0)), Some(Art::Feuerwerk), "Silvester");
        assert_eq!(nach_kalender(ms(2027, 1, 1, 22, 59)), Some(Art::Feuerwerk), "Neujahr");
        assert_eq!(nach_kalender(ms(2027, 1, 1, 23, 0)), None);
        assert_eq!(nach_kalender(ms(2027, 11, 27, 23, 0)), Some(Art::Schnee), "erster Advent 2027 ist der 28.11.");
        assert_eq!(nach_kalender(ms(2028, 12, 2, 12, 0)), None, "erster Advent 2028 ist der 3.12.");
        assert_eq!(nach_kalender(ms(2026, 7, 1, 12, 0)), None);
    }

    #[test]
    fn ohne_einstellung_kein_schmuck() {
        let advent = ms(2026, 12, 6, 12, 0);
        assert_eq!(wahl(None, advent), None);
        assert_eq!(wahl(Some("aus"), advent), None);
        assert_eq!(wahl(Some("kalender"), advent), Some(Art::Schnee));
        assert_eq!(wahl(Some("kalender"), ms(2026, 7, 1, 12, 0)), None);
        assert_eq!(wahl(Some("feuerwerk"), advent), Some(Art::Feuerwerk));
    }

    #[test]
    fn schalter_in_beiden_sprachen() {
        let s = html(Art::Schnee, Sprache::De, "/np", 2027);
        assert!(s.contains("> Schnee aus</label>") && s.contains(r#"aria-hidden="true"><span>❄</span>"#) && s.contains("prefers-reduced-motion"));
        assert_eq!(s.matches("<span>").count(), 16);
        assert!(s.contains(r#"<script src="/np/static/schmuck.js?v="#) && !s.contains("<script>"), "kein Inline-Skript wegen der CSP");
        let f = html(Art::Feuerwerk, Sprache::En, "", 2027);
        assert!(f.contains("> Fireworks off</label>") && f.matches("<i></i>").count() == 6 && f.contains("<b>2027</b>"));
        assert!(!s.contains("<b>"), "Jahreszahl nur beim Feuerwerk");
    }

    #[test]
    fn neues_jahr_an_silvester_und_neujahr() {
        assert_eq!(neues_jahr(ms(2026, 12, 31, 12, 0)), 2027, "Silvester");
        assert_eq!(neues_jahr(ms(2026, 12, 31, 23, 30)), 2027, "Neujahr nach MEZ");
        assert_eq!(neues_jahr(ms(2027, 1, 1, 12, 0)), 2027);
        assert_eq!(neues_jahr(ms(2026, 12, 5, 12, 0)), 2027, "Vorschau im Advent");
        assert_eq!(neues_jahr(ms(2027, 3, 1, 12, 0)), 2027);
    }
}
