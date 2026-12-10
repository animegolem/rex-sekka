//! Local Hotaru look: the bar along the window's bottom, as Hotaru's status bar (22 pt, the
//! toolbar's fill, a line along its top). The agents running anywhere on this host by icon
//! at the left; the host and how it is reached at the right.
use super::{
    activity::tab_programs, program_icons::ProgramIcon, theme::*, widgets::program_glyph,
    workspace::Workspace,
};
use rune::{El, el, row, text};

pub const HEIGHT: f32 = 22.;

/// The icon set's coding agents, by slug.
const AGENTS: &[&str] = &[
    "amp",
    "antigravity",
    "claude-code",
    "codex",
    "copilot",
    "crush",
    "cursor",
    "devin",
    "droid",
    "gemini",
    "goose",
    "grok",
    "hermes",
    "ibm-bob",
    "junie",
    "kimi",
    "kiro",
    "mistral",
    "openclaw",
    "opencode",
    "pi",
    "poolside",
    "prime-agent",
];

/// Each agent running in any pane of any session this host has told us about, once, in
/// name order, with how many panes run it.
fn agents(s: &Workspace) -> Vec<(&'static ProgramIcon, usize)> {
    let model = s.model();
    let mut found: Vec<(&'static ProgramIcon, usize)> = Vec::new();
    for view in model.views.values() {
        for tab in &view.windows {
            for program in tab_programs(model, tab) {
                let icon = program.icon();
                if !AGENTS.contains(&icon.slug) {
                    continue;
                }
                match found.iter_mut().find(|(other, _)| other.slug == icon.slug) {
                    Some((_, count)) => *count += 1,
                    None => found.push((icon, 1)),
                }
            }
        }
    }
    found.sort_by_key(|(icon, _)| icon.name);
    found
}

/// How the host is reached, from its saved endpoint.
fn reach(endpoint: &str) -> &'static str {
    if endpoint.is_empty() || endpoint.starts_with("unix:") {
        "Local"
    } else if endpoint.starts_with("ssh:") {
        "SSH"
    } else if endpoint.contains(".ts.net") {
        "Tailscale"
    } else {
        "Remote"
    }
}

pub fn status_bar(s: &Workspace) -> El {
    let host = &s.settings.hosts[s.active];
    let connected = s.model().connected;
    let mut bar = row()
        .key("status-bar")
        .w_full()
        .h(HEIGHT)
        .px(10.)
        .gap(10.)
        .center_y()
        .fill(rgb(popover()))
        .border_sides(
            [1., 0., 0., 0.],
            palette().border_subtle.map_or_else(|| tint(0.12), rgb),
        );
    for (icon, count) in agents(s) {
        let mut cell = row()
            .key(format!("status-agent:{}", icon.slug))
            .gap(3.)
            .center_y()
            .help(if count == 1 {
                icon.name.to_owned()
            } else {
                format!("{} · {count} panes", icon.name)
            })
            .child(program_glyph(
                icon,
                14.,
                rgb(super::tab_icons::glyph_tint(icon.tint, palette().dark)),
            ));
        if count > 1 {
            cell = cell.child(text(count.to_string()).font(mono(10.5)).color(rgb(muted())));
        }
        bar = bar.child(cell);
    }
    // The first launch's setup view has no server yet, so there is no host to name.
    if s.first_run() {
        return bar;
    }
    bar.child(el().grow(1.)).child(
        text(if connected {
            format!("{}: {}", host.label, reach(&host.endpoint))
        } else {
            format!("{}: Reconnecting", host.label)
        })
        .key("status-host")
        .font(mono(11.))
        .color(rgb(if connected { muted() } else { warning() })),
    )
}
