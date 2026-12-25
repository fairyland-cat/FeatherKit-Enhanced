//! X.509 / PEM / DER certificate inspector with multi-certificate chain switching.

use std::fs;
use std::path::PathBuf;

use cpui::{FileDialog, IconName, Ui, t};
use featherkit_core::encode::x509::{
    CertValidityStatus, ParsedCert, parse_certificate_bytes, parse_pem_certificates,
};
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the X.509 Certificate Inspector tool.
#[derive(Default)]
pub struct CertInspectorTool {
    input: String,
    certs: Vec<ParsedCert>,
    selected: usize,
    json_cache: String,
    error: Option<String>,
    dirty: bool,
}

impl CertInspectorTool {
    fn recompute_text(&mut self) {
        self.error = None;
        if self.input.trim().is_empty() {
            self.certs.clear();
            self.selected = 0;
            self.json_cache.clear();
            return;
        }
        match parse_pem_certificates(&self.input) {
            Ok(list) => {
                self.certs = list;
                self.selected = 0;
                self.refresh_json_cache();
            }
            Err(err) => {
                self.certs.clear();
                self.selected = 0;
                self.json_cache.clear();
                self.error = Some(err.to_string());
            }
        }
    }

    fn load_file(&mut self, path: &PathBuf) {
        self.error = None;
        match fs::read(path) {
            Ok(bytes) => {
                if let Ok(text) = std::str::from_utf8(&bytes)
                    && text.contains("-----BEGIN ")
                {
                    self.input = text.to_owned();
                } else {
                    self.input.clear();
                }
                match parse_certificate_bytes(&bytes) {
                    Ok(list) => {
                        self.certs = list;
                        self.selected = 0;
                        self.refresh_json_cache();
                    }
                    Err(err) => {
                        self.certs.clear();
                        self.selected = 0;
                        self.json_cache.clear();
                        self.error = Some(err.to_string());
                    }
                }
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }

    fn refresh_json_cache(&mut self) {
        self.json_cache = self
            .certs
            .get(self.selected)
            .map(ParsedCert::to_pretty_json)
            .unwrap_or_default();
    }
}

impl Tool for CertInspectorTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let open_key = ("cert-inspector", "open-file");
        if let Some(paths) = ui.file_dialog_result(open_key)
            && let Some(path) = paths.first().cloned()
        {
            self.load_file(&path);
        }

        w::toolbar(
            ui,
            self,
            |ui, this| {
                if ui
                    .button(t!("cert-open-file"))
                    .outline()
                    .icon(IconName::FileOpen)
                    .clicked()
                {
                    let dialog = FileDialog::open_file()
                        .filter("Certificates", &["pem", "crt", "cer", "der"]);
                    ui.show_file_dialog(open_key, dialog);
                }
                if this.certs.len() > 1 {
                    let prev = this.selected;
                    let labels: Vec<(usize, String)> = (0..this.certs.len())
                        .map(|i| {
                            (
                                i,
                                t!("cert-select", index = i + 1, total = this.certs.len())
                                    .to_string(),
                            )
                        })
                        .collect();
                    let opts: Vec<(usize, &str)> =
                        labels.iter().map(|(i, s)| (*i, s.as_str())).collect();
                    if ui.select(&mut this.selected, &opts).w(180).changed()
                        && this.selected != prev
                    {
                        this.refresh_json_cache();
                    }
                }
            },
            |ui, this| {
                let has_json = !this.json_cache.is_empty();
                if let Some(target) =
                    w::send_to_menu(ui, &[ToolId::JsonFormatter, ToolId::JsonPath], has_json)
                {
                    *cx.navigate = Some((target, this.json_cache.clone()));
                }
            },
        );

        let spec = w::IoSpec::new("cert-pem")
            .syntax_in(Language::Pem)
            .allow_open(false)
            .allow_swap(false);
        if w::input_panel(ui, &spec, t!("cert-input"), &mut self.input, 5) {
            self.dirty = true;
        }

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        if let Some(cert) = self.certs.get(self.selected) {
            ui.flow().w_fill().gap(8).items_center().children(|ui| {
                ui.badge(format!("X.509 v{}", cert.version)).primary();
                ui.badge(&cert.public_key_detail);
                match cert.validity_status {
                    CertValidityStatus::Valid => {
                        ui.badge(t!("cert-status-valid", days = cert.days_remaining))
                            .success()
                            .icon(IconName::ShieldCheck);
                    }
                    CertValidityStatus::Expired => {
                        ui.badge(t!("cert-status-expired", days = cert.days_remaining.abs()))
                            .danger()
                            .icon(IconName::Error);
                    }
                    CertValidityStatus::NotYetValid => {
                        ui.badge(t!("cert-status-not-yet", days = cert.days_remaining))
                            .warning();
                    }
                }
                if let Some(is_ca) = cert.is_ca {
                    let label = if is_ca {
                        t!("cert-ca-yes")
                    } else {
                        t!("cert-ca-no")
                    };
                    ui.badge(label);
                }
            });

            w::group_section(ui, t!("cert-summary"), |ui| {
                w::value_row(ui, t!("cert-subject"), &cert.subject);
                w::value_row(ui, t!("cert-issuer"), &cert.issuer);
                w::value_row(ui, t!("cert-not-before"), &cert.not_before);
                w::value_row(ui, t!("cert-not-after"), &cert.not_after);
                w::value_row(ui, t!("cert-serial"), &cert.serial_hex);
                w::value_row(ui, t!("cert-sig-alg"), &cert.signature_algorithm);
                w::value_row(ui, t!("cert-pubkey"), &cert.public_key_detail);
                if let Some(is_ca) = cert.is_ca {
                    let ca_text = match (is_ca, cert.path_len_constraint) {
                        (true, Some(len)) => format!("CA:TRUE, pathlen:{len}"),
                        (true, None) => "CA:TRUE".to_owned(),
                        (false, _) => "CA:FALSE".to_owned(),
                    };
                    w::value_row(ui, t!("cert-ca"), &ca_text);
                }
            });

            if !cert.san.is_empty()
                || !cert.key_usage.is_empty()
                || !cert.extended_key_usage.is_empty()
            {
                w::group_section(ui, t!("cert-san"), |ui| {
                    if !cert.san.is_empty() {
                        let san_joined = cert.san.join(", ");
                        w::value_row(ui, "SAN", &san_joined);
                    }
                    if !cert.key_usage.is_empty() {
                        let ku = cert.key_usage.join(", ");
                        w::value_row(ui, t!("cert-key-usage"), &ku);
                    }
                    if !cert.extended_key_usage.is_empty() {
                        let eku = cert.extended_key_usage.join(", ");
                        w::value_row(ui, t!("cert-eku"), &eku);
                    }
                });
            }

            w::group_section(ui, t!("cert-fingerprints"), |ui| {
                w::value_row(ui, "SHA-256", &cert.sha256_fingerprint);
                w::value_row(ui, "SHA-1", &cert.sha1_fingerprint);
            });
        } else if self.error.is_none() {
            let panel_bg = crate::theme::group_bg(&ui.theme());
            ui.column()
                .w_fill()
                .py(32)
                .center()
                .bg(panel_bg)
                .rounded(crate::theme::RADIUS_PANEL)
                .children(|ui| {
                    ui.empty(t!("cert-empty")).icon(IconName::FileLock);
                });
        }

        if self.dirty {
            self.recompute_text();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.dirty = true;
    }

    fn files_dropped(&mut self, paths: &[PathBuf]) -> bool {
        let Some(first) = paths.first() else {
            return false;
        };
        self.load_file(first);
        true
    }

    fn output_text(&self) -> Option<&str> {
        (!self.json_cache.is_empty()).then_some(self.json_cache.as_str())
    }
}
