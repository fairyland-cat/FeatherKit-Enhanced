//! JWT Debugger (Decode, Claims, HS256/384/512 Verification, and Encode).

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::encode::jwt::{
    DecodedJwt, JwtAlg, TokenTimeStatus, VerifyStatus, decode_jwt, encode_jwt, verify_jwt,
};
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum JwtTab {
    #[default]
    Decode,
    Encode,
}

/// UI state for the JWT Debugger tool.
pub struct JwtTool {
    tab: JwtTab,
    // Decode state
    token_input: String,
    verify_secret: String,
    verify_secret_b64: bool,
    decoded: Option<DecodedJwt>,
    verify_status: VerifyStatus,
    decode_error: Option<String>,
    decode_dirty: bool,
    // Encode state
    enc_alg: JwtAlg,
    enc_header: String,
    enc_payload: String,
    enc_secret: String,
    enc_secret_b64: bool,
    enc_output: String,
    enc_error: Option<String>,
    encode_dirty: bool,
}

impl Default for JwtTool {
    fn default() -> Self {
        Self {
            tab: JwtTab::Decode,
            token_input: String::new(),
            verify_secret: String::new(),
            verify_secret_b64: false,
            decoded: None,
            verify_status: VerifyStatus::Unverified,
            decode_error: None,
            decode_dirty: false,
            enc_alg: JwtAlg::Hs256,
            enc_header: "{\n  \"alg\": \"HS256\",\n  \"typ\": \"JWT\"\n}".to_owned(),
            enc_payload: "{\n  \"sub\": \"1234567890\",\n  \"name\": \"FeatherKit\"\n}".to_owned(),
            enc_secret: "your-256-bit-secret".to_owned(),
            enc_secret_b64: false,
            enc_output: String::new(),
            enc_error: None,
            encode_dirty: true,
        }
    }
}

impl JwtTool {
    fn recompute_decode(&mut self) {
        self.decode_error = None;
        if self.token_input.trim().is_empty() {
            self.decoded = None;
            self.verify_status = VerifyStatus::Unverified;
            return;
        }
        match decode_jwt(&self.token_input) {
            Ok(dec) => {
                self.verify_status = verify_jwt(&dec, &self.verify_secret, self.verify_secret_b64);
                self.decoded = Some(dec);
            }
            Err(err) => {
                self.decoded = None;
                self.verify_status = VerifyStatus::Unverified;
                self.decode_error = Some(err.to_string());
            }
        }
    }

    fn recompute_encode(&mut self) {
        self.enc_error = None;
        match encode_jwt(
            &self.enc_header,
            &self.enc_payload,
            self.enc_alg,
            &self.enc_secret,
            self.enc_secret_b64,
        ) {
            Ok(tok) => self.enc_output = tok,
            Err(err) => {
                self.enc_output.clear();
                self.enc_error = Some(err.to_string());
            }
        }
    }
}

impl Tool for JwtTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let tabs = [
            (JwtTab::Decode, t!("jwt-tab-decode")),
            (JwtTab::Encode, t!("jwt-tab-encode")),
        ];
        ui.tabs(&mut self.tab, &tabs).line();

        match self.tab {
            JwtTab::Decode => self.ui_decode(ui, cx),
            JwtTab::Encode => self.ui_encode(ui),
        }

        if self.decode_dirty {
            self.recompute_decode();
            self.decode_dirty = false;
        }
        if self.encode_dirty {
            self.recompute_encode();
            self.encode_dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.tab = JwtTab::Decode;
        self.token_input = text.to_owned();
        self.decode_dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        match self.tab {
            JwtTab::Decode => self.decoded.as_ref().map(|d| d.payload_json.as_str()),
            JwtTab::Encode => (!self.enc_output.is_empty()).then_some(self.enc_output.as_str()),
        }
    }
}

impl JwtTool {
    fn ui_decode(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let spec = w::IoSpec::new("jwt-token")
            .allow_open(true)
            .allow_swap(false);
        if w::input_panel(ui, &spec, t!("jwt-token"), &mut self.token_input, 4) {
            self.decode_dirty = true;
        }

        if let Some(ref err) = self.decode_error {
            ui.alert(err).title(t!("common-error")).danger();
            return;
        }

        let Some(ref dec) = self.decoded else {
            return;
        };

        // Status badges + Open Payload in JSON Formatter
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .gap(8)
            .children(|ui| {
                ui.flow().gap(8).children(|ui| {
                    ui.badge(&dec.algorithm).primary();
                    match dec.time_status {
                        TokenTimeStatus::Active => {
                            ui.badge(t!("jwt-active")).success();
                        }
                        TokenTimeStatus::Expired => {
                            ui.badge(t!("jwt-expired")).danger();
                        }
                        TokenTimeStatus::NotYetValid => {
                            ui.badge(t!("jwt-not-yet-valid")).warning();
                        }
                        TokenTimeStatus::Unknown => {}
                    }
                    match self.verify_status {
                        VerifyStatus::Valid => {
                            ui.badge(t!("jwt-sig-valid"))
                                .success()
                                .icon(IconName::ShieldCheck);
                        }
                        VerifyStatus::Invalid => {
                            ui.badge(t!("jwt-sig-invalid"))
                                .danger()
                                .icon(IconName::Error);
                        }
                        VerifyStatus::Unverified => {
                            ui.badge(t!("jwt-sig-unverified"));
                        }
                        VerifyStatus::UnsupportedAlgorithm => {
                            ui.badge(t!("jwt-sig-unsupported")).warning();
                        }
                    }
                });

                if let Some(target) =
                    w::send_to_menu(ui, &[ToolId::JsonFormatter, ToolId::JsonPath], true)
                {
                    *cx.navigate = Some((target, dec.payload_json.clone()));
                }
            });

        // Header & Payload panels
        let wide = ui.available_width() >= 800.0;
        let header_spec = w::IoSpec::new("jwt-header")
            .save_name("header.json")
            .syntax(Language::Json);
        let payload_spec = w::IoSpec::new("jwt-payload")
            .save_name("payload.json")
            .syntax(Language::Json);
        if wide {
            ui.row().w_fill().gap(12).items_start().children(|ui| {
                ui.column().w_fill().children(|ui| {
                    w::output_panel(
                        ui,
                        &header_spec,
                        t!("jwt-header"),
                        &dec.header_json,
                        None,
                        8,
                    );
                });
                ui.column().w_fill().children(|ui| {
                    w::output_panel(
                        ui,
                        &payload_spec,
                        t!("jwt-payload"),
                        &dec.payload_json,
                        None,
                        8,
                    );
                });
            });
        } else {
            w::output_panel(
                ui,
                &header_spec,
                t!("jwt-header"),
                &dec.header_json,
                None,
                6,
            );
            w::output_panel(
                ui,
                &payload_spec,
                t!("jwt-payload"),
                &dec.payload_json,
                None,
                8,
            );
        }

        // Standard claims table
        if !dec.claims.is_empty() {
            w::section(ui, t!("jwt-claims"), |ui| {
                let c1 = t!("jwt-claim-name").to_string();
                let c2 = t!("jwt-claim-value").to_string();
                let c3 = t!("jwt-claim-info").to_string();
                let cols = [
                    TableColumn::new(&c1).w(90),
                    TableColumn::new(&c2).w(200),
                    TableColumn::new(&c3).w_fill(),
                ];
                let h = (dec.claims.len() as f32 * 30.0 + 36.0).min(240.0);
                ui.table(&cols, dec.claims.len()).h(h).show(|row, i| {
                    row.text(&dec.claims[i].name).mono();
                    row.text(&dec.claims[i].raw_value).mono();
                    row.text(&dec.claims[i].interpretation);
                });
            });
        }

        // Verification section
        let is_asym = dec.is_asymmetric();
        w::group_section(ui, t!("jwt-verify-section"), |ui| {
            if self.verify_status == VerifyStatus::UnsupportedAlgorithm {
                ui.alert(t!("jwt-sig-unsupported")).warning();
            } else if is_asym {
                let pubkey_spec = w::IoSpec::new("jwt-pubkey")
                    .filter("PEM / JWK", &["pem", "crt", "cer", "pub", "json", "jwk"])
                    .syntax_in(Language::Pem)
                    .allow_swap(false);
                if w::input_panel(
                    ui,
                    &pubkey_spec,
                    t!("jwt-pubkey"),
                    &mut self.verify_secret,
                    5,
                ) {
                    self.decode_dirty = true;
                }
                ui.text(t!("jwt-pubkey-hint")).text_sm().muted();
            } else {
                w::option_row(ui, IconName::Key, t!("jwt-secret"), None::<&str>, |ui| {
                    if ui
                        .text_input(&mut self.verify_secret)
                        .placeholder(t!("jwt-secret-placeholder"))
                        .w(280)
                        .changed()
                    {
                        self.decode_dirty = true;
                    }
                });
                w::option_row(
                    ui,
                    IconName::FileBinary,
                    t!("jwt-secret-base64"),
                    None::<&str>,
                    |ui| {
                        if ui.switch(&mut self.verify_secret_b64, "").changed() {
                            self.decode_dirty = true;
                        }
                    },
                );
            }
        });
    }

    fn ui_encode(&mut self, ui: &mut Ui<'_>) {
        w::group(ui, |ui| {
            w::option_row(
                ui,
                IconName::Shield,
                t!("jwt-algorithm"),
                None::<&str>,
                |ui| {
                    let algs = [
                        (JwtAlg::Hs256, "HS256"),
                        (JwtAlg::Hs384, "HS384"),
                        (JwtAlg::Hs512, "HS512"),
                    ];
                    if ui.select(&mut self.enc_alg, &algs).w(140).changed() {
                        self.encode_dirty = true;
                    }
                },
            );
            w::option_row(ui, IconName::Key, t!("jwt-secret"), None::<&str>, |ui| {
                if ui
                    .text_input(&mut self.enc_secret)
                    .placeholder(t!("jwt-secret-placeholder"))
                    .w(280)
                    .changed()
                {
                    self.encode_dirty = true;
                }
            });
            w::option_row(
                ui,
                IconName::FileBinary,
                t!("jwt-secret-base64"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.enc_secret_b64, "").changed() {
                        self.encode_dirty = true;
                    }
                },
            );
        });

        let h_spec = w::IoSpec::new("jwt-enc-h")
            .syntax(Language::Json)
            .allow_open(false);
        let p_spec = w::IoSpec::new("jwt-enc-p")
            .syntax(Language::Json)
            .allow_open(false);
        let wide = ui.available_width() >= 800.0;
        if wide {
            ui.row().w_fill().gap(12).items_start().children(|ui| {
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &h_spec, t!("jwt-header"), &mut self.enc_header, 7) {
                        self.encode_dirty = true;
                    }
                });
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &p_spec, t!("jwt-payload"), &mut self.enc_payload, 7) {
                        self.encode_dirty = true;
                    }
                });
            });
        } else {
            if w::input_panel(ui, &h_spec, t!("jwt-header"), &mut self.enc_header, 5) {
                self.encode_dirty = true;
            }
            if w::input_panel(ui, &p_spec, t!("jwt-payload"), &mut self.enc_payload, 6) {
                self.encode_dirty = true;
            }
        }

        let out_spec = w::IoSpec::new("jwt-enc-out").save_name("token.jwt");
        w::output_panel(
            ui,
            &out_spec,
            t!("jwt-token"),
            &self.enc_output,
            self.enc_error.as_deref(),
            4,
        );
    }
}
