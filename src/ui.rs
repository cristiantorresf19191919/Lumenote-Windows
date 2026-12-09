// Intent: ordinary writing first, deliberate code formatting second. The Mac
// identity is retained through graphite glass, lime emphasis and soft capsule motion.
use eframe::egui::{self, Color32, RichText, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use lumenote_windows::{
    format,
    pages::{Block, Kind, Page},
    syntax,
    vault::{Settings, Vault},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
const ACCENT: Color32 = Color32::from_rgb(180, 237, 22);
pub struct Notebook {
    settings: Settings,
    settings_valid: bool,
    vault: Option<Vault>,
    notes: Vec<PathBuf>,
    current: Option<PathBuf>,
    source: String,
    page: Page,
    active: Option<usize>,
    selection: Option<std::ops::Range<usize>>,
    dirty: bool,
    last_edit: Instant,
    status: String,
    error: Option<String>,
    filter: String,
    vault_input: String,
    name: String,
    rename: bool,
    cache: CommonMarkCache,
    images: BTreeMap<PathBuf, egui::TextureHandle>,
    history: bool,
    history_source: Option<String>,
    sidebar: bool,
    word_count: usize,
}
impl Notebook {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let result = Settings::load();
        let settings_valid = result.is_ok();
        let mut error = result.as_ref().err().cloned();
        let settings = result.unwrap_or_default();
        let vault = match Vault::open(&settings.root) {
            Ok(v) => Some(v),
            Err(e) => {
                error = Some(e);
                None
            }
        };
        let notes = vault
            .as_ref()
            .and_then(|v| v.notes().ok())
            .unwrap_or_default();
        let vault_input = settings.root.display().to_string();
        let mut app = Self {
            settings,
            settings_valid,
            vault,
            notes,
            current: None,
            source: String::new(),
            page: Page::default(),
            active: None,
            selection: None,
            dirty: false,
            last_edit: Instant::now(),
            status: "Saved locally".into(),
            error,
            filter: String::new(),
            vault_input,
            name: String::new(),
            rename: false,
            cache: CommonMarkCache::default(),
            images: BTreeMap::new(),
            history: false,
            history_source: None,
            sidebar: true,
            word_count: 0,
        };
        app.theme(&cc.egui_ctx);
        crate::design::chrome(cc, app.settings.theme == "Dark");
        if let Some(path) = app.settings.recent.clone().filter(|p| p.is_file()) {
            app.open(path);
        } else if let Some(path) = app.notes.first().cloned() {
            app.open(path);
        }
        app
    }
    fn theme(&self, ctx: &egui::Context) {
        ctx.set_visuals(if self.settings.theme == "Dark" {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        crate::design::configure(ctx, ACCENT, self.settings.theme == "Dark");
    }
    fn changed(&mut self) {
        self.dirty = true;
        self.last_edit = Instant::now();
        self.status = "Saving…".into();
    }
    fn sync_source(&mut self) {
        if self.settings.mode == "Pages" {
            self.source = self.page.encode();
        }
    }
    fn save(&mut self) -> bool {
        self.sync_source();
        self.word_count = self.source.split_whitespace().count();
        if self.dirty
            && let (Some(vault), Some(path)) = (&self.vault, &self.current)
        {
            match vault.save(path, &self.source) {
                Ok(()) => {
                    self.dirty = false;
                    self.status = "Saved locally".into();
                }
                Err(e) => {
                    self.error = Some(e);
                    self.status = "Save failed — text retained".into();
                    return false;
                }
            }
        }
        if self.settings_valid
            && let Err(e) = self.settings.save()
        {
            self.error = Some(e);
        }
        true
    }
    fn refresh(&mut self) {
        if let Some(v) = &self.vault {
            match v.notes() {
                Ok(paths) => self.notes = paths,
                Err(e) => self.error = Some(e),
            }
        }
    }
    fn open(&mut self, path: PathBuf) {
        if !self.save() {
            return;
        }
        if let Some(v) = &self.vault {
            match v.read(&path) {
                Ok(text) => {
                    self.word_count = text.split_whitespace().count();
                    self.source = text;
                    self.page = Page::parse(&self.source);
                    self.name = path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    self.current = Some(path.clone());
                    self.settings.recent = Some(path);
                    self.active = None;
                    self.selection = None;
                    self.images.clear();
                    self.dirty = false;
                }
                Err(e) => self.error = Some(e),
            }
        }
    }
    fn create(&mut self) {
        if !self.save() {
            return;
        }
        if let Some(v) = &self.vault {
            let mut index = 1;
            loop {
                let title = if index == 1 {
                    "Untitled".into()
                } else {
                    format!("Untitled {index}")
                };
                if !v.root.join(format!("{title}.md")).exists() {
                    match v.create(&title) {
                        Ok(path) => {
                            self.open(path);
                            self.refresh();
                            self.rename = true;
                        }
                        Err(e) => self.error = Some(e),
                    }
                    break;
                }
                index += 1;
            }
        }
    }
    fn set_mode(&mut self, mode: &str) {
        self.sync_source();
        if mode == "Pages" {
            self.page = Page::parse(&self.source);
        }
        self.settings.mode = mode.into();
        self.active = None;
        self.selection = None;
    }
    fn paste_image(&mut self, ctx: &egui::Context) {
        if self.current.is_none() {
            self.error = Some("Create or open a note first".into());
            return;
        }
        let Some(v) = &self.vault else {
            return;
        };
        match v.paste_image() {
            Ok(path) => {
                if self.settings.mode == "Pages" {
                    let at = self
                        .active
                        .map(|i| i + 1)
                        .unwrap_or(self.page.blocks.len())
                        .min(self.page.blocks.len());
                    self.page
                        .blocks
                        .insert(at, Block::new(Kind::Image(path.clone()), path));
                } else {
                    let at = self
                        .selection
                        .clone()
                        .map(|r| format::char_range_to_bytes(&self.source, r).end)
                        .unwrap_or(self.source.len());
                    self.source
                        .insert_str(at, &format!("\n\n![Screenshot]({path})\n\n"));
                }
                self.changed();
                ctx.request_repaint();
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn transform(&mut self, action: &str) {
        if self.current.is_none() {
            return;
        }
        let pages = self.settings.mode == "Pages";
        let text = if pages {
            self.active
                .and_then(|i| self.page.blocks.get(i))
                .map(|b| b.text.clone())
                .unwrap_or_default()
        } else {
            self.source.clone()
        };
        if pages && self.active.is_none() {
            self.error = Some("Click a paragraph first, then choose formatting".into());
            return;
        }
        let chars = self
            .selection
            .clone()
            .filter(|r| r.start < r.end)
            .unwrap_or(0..text.chars().count());
        let range = format::char_range_to_bytes(&text, chars);
        let selected = &text[range.clone()];
        let replacement = match action {
            "Code" => format::fenced(selected, format::language(selected)),
            "Format cURL" => match format::curl(selected) {
                Ok(formatted) => format::fenced(&formatted, "bash"),
                Err(e) => {
                    self.error = Some(e);
                    return;
                }
            },
            "Bold" => format!("**{selected}**"),
            "Italic" => format!("*{selected}*"),
            "Heading" => format!("# {selected}"),
            "Bullet" => selected
                .lines()
                .map(|l| format!("- {l}"))
                .collect::<Vec<_>>()
                .join("\n"),
            "Task" => selected
                .lines()
                .map(|l| format!("- [ ] {l}"))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => selected.to_owned(),
        };
        let mut updated = text;
        updated.replace_range(range, &replacement);
        if pages {
            if let Some(index) = self.active {
                let replacement = Page::parse(&(updated + "\n\n"));
                self.page.blocks.splice(index..=index, replacement.blocks);
                self.active = None;
            }
        } else {
            self.source = updated;
        }
        self.selection = None;
        self.changed();
    }
    fn image(&mut self, ui: &mut egui::Ui, path: &str) {
        let Some(v) = &self.vault else {
            return;
        };
        let decoded = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
        let path = decoded.as_ref();
        let full = self
            .current
            .as_ref()
            .and_then(|p| p.parent())
            .unwrap_or(&v.root)
            .join(path);
        if !v.contained(&full) {
            ui.label("Image is outside the vault");
            return;
        }
        if !self.images.contains_key(&full) {
            match std::fs::metadata(&full) {
                Ok(meta) if meta.len() <= 32 * 1024 * 1024 => {
                    match image::ImageReader::open(&full).and_then(|r| r.with_guessed_format()) {
                        Ok(mut reader) => {
                            let mut limits = image::Limits::default();
                            limits.max_alloc = Some(128 * 1024 * 1024);
                            limits.max_image_width = Some(16384);
                            limits.max_image_height = Some(16384);
                            reader.limits(limits);
                            match reader.decode() {
                                Ok(image) => {
                                    let image = image.thumbnail(1800, 1800).into_rgba8();
                                    let texture = ui.ctx().load_texture(
                                        full.display().to_string(),
                                        egui::ColorImage::from_rgba_unmultiplied(
                                            [image.width() as usize, image.height() as usize],
                                            image.as_raw(),
                                        ),
                                        egui::TextureOptions::LINEAR,
                                    );
                                    self.images.insert(full.clone(), texture);
                                }
                                Err(e) => {
                                    ui.label(format!("Image unavailable: {e}"));
                                    return;
                                }
                            }
                        }
                        Err(e) => {
                            ui.label(e.to_string());
                            return;
                        }
                    }
                }
                _ => {
                    ui.label("Image file unavailable or too large");
                    return;
                }
            }
        }
        if let Some(texture) = self.images.get(&full) {
            let width = ui.available_width().min(texture.size()[0] as f32);
            let height = width * texture.size()[1] as f32 / texture.size()[0] as f32;
            ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::new(width, height)));
        }
    }
    fn pages_editor(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        let mut remove = None;
        for index in 0..self.page.blocks.len() {
            let kind = self.page.blocks[index].kind.clone();
            match kind {
                Kind::Spacer => ui.add_space(8.),
                Kind::Image(path) => {
                    self.image(ui, &path);
                    if ui.small_button("Remove image from page").clicked() {
                        remove = Some(index);
                    }
                }
                Kind::Code(language) => {
                    let dark = self.settings.theme == "Dark";
                    crate::design::glass()
                        .fill(if dark {
                            Color32::from_rgb(16, 17, 19)
                        } else {
                            Color32::from_gray(242)
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut chosen = language.clone();
                                egui::ComboBox::from_id_salt(("language", index))
                                    .selected_text(if chosen.is_empty() { "Code" } else { &chosen })
                                    .show_ui(ui, |ui| {
                                        for language in [
                                            "javascript",
                                            "typescript",
                                            "java",
                                            "kotlin",
                                            "json",
                                            "bash",
                                            "python",
                                            "swift",
                                            "url",
                                            "text",
                                        ] {
                                            ui.selectable_value(
                                                &mut chosen,
                                                language.into(),
                                                language,
                                            );
                                        }
                                    });
                                if chosen != language {
                                    self.page.blocks[index].kind = Kind::Code(chosen);
                                    self.page.blocks[index].dirty = true;
                                    changed = true;
                                }
                                if ui.small_button("Copy").clicked() {
                                    ui.ctx().copy_text(self.page.blocks[index].text.clone());
                                }
                                if ui.small_button("Plain text").clicked() {
                                    self.page.blocks[index].kind = Kind::Paragraph;
                                    self.page.blocks[index].dirty = true;
                                    changed = true;
                                }
                            });
                            let size = self.settings.font_size * 0.9;
                            let mut layouter = |ui: &egui::Ui, text: &str, width: f32| {
                                let mut job = syntax::cached(ui.ctx(), text, &language, dark, size);
                                job.wrap.max_width = width;
                                ui.fonts(|fonts| fonts.layout_job(job))
                            };
                            let output =
                                egui::TextEdit::multiline(&mut self.page.blocks[index].text)
                                    .id_salt(("code", index))
                                    .code_editor()
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(2)
                                    .frame(false)
                                    .layouter(&mut layouter)
                                    .show(ui);
                            if output.response.has_focus() {
                                self.active = Some(index);
                                self.selection =
                                    output.cursor_range.map(|r| r.as_sorted_char_range());
                            }
                            if output.response.changed() {
                                self.page.blocks[index].dirty = true;
                                changed = true;
                            }
                        });
                }
                Kind::Paragraph | Kind::Heading(_) => {
                    let editing = self.active == Some(index);
                    if editing {
                        let size = if let Kind::Heading(level) = kind {
                            self.settings.font_size + (7 - level.min(6)) as f32 * 2.
                        } else {
                            self.settings.font_size
                        };
                        let output = egui::TextEdit::multiline(&mut self.page.blocks[index].text)
                            .id_salt(("paragraph", index))
                            .font(egui::FontId::proportional(size))
                            .desired_width(f32::INFINITY)
                            .desired_rows(1)
                            .frame(false)
                            .show(ui);
                        if output.response.has_focus() {
                            self.selection = output.cursor_range.map(|r| r.as_sorted_char_range());
                        }
                        if output.response.changed() {
                            self.page.blocks[index].dirty = true;
                            changed = true;
                        }
                    } else {
                        let text = self.page.blocks[index].text.clone();
                        let display = if let Kind::Heading(level) = kind {
                            format!("{} {text}", "#".repeat(level))
                        } else if text.is_empty() {
                            "Click to start writing…".into()
                        } else {
                            text
                        };
                        let before = ui.cursor().min;
                        CommonMarkViewer::new().show(ui, &mut self.cache, &display);
                        let after = ui.cursor().min;
                        let rect = egui::Rect::from_min_max(
                            before,
                            egui::pos2(ui.max_rect().right(), after.y.max(before.y + 30.)),
                        );
                        if ui
                            .interact(
                                rect,
                                egui::Id::new(("paragraph-view", index)),
                                egui::Sense::click(),
                            )
                            .clicked()
                        {
                            self.active = Some(index);
                            self.selection = None;
                        }
                    }
                }
            }
            ui.add_space(8.);
        }
        if let Some(index) = remove {
            self.page.blocks.remove(index);
            changed = true;
        }
        if ui.button("+ Add paragraph").clicked() {
            self.page
                .blocks
                .push(Block::new(Kind::Paragraph, String::new()));
            self.active = Some(self.page.blocks.len() - 1);
            changed = true;
        }
        if changed {
            self.changed();
        }
    }
    fn source_editor(&mut self, ui: &mut egui::Ui) {
        let output = egui::TextEdit::multiline(&mut self.source)
            .id_salt("markdown-source")
            .font(egui::FontId::monospace(self.settings.font_size * 0.9))
            .desired_width(f32::INFINITY)
            .desired_rows(40)
            .frame(false)
            .show(ui);
        if output.response.has_focus() {
            self.selection = output.cursor_range.map(|r| r.as_sorted_char_range());
        }
        if output.response.changed() {
            self.changed();
        }
    }
    fn preview(&mut self, ui: &mut egui::Ui) {
        let page = Page::parse(&self.source);
        for block in page.blocks {
            match block.kind {
                Kind::Image(path) => self.image(ui, &path),
                Kind::Code(lang) => {
                    let job = syntax::cached(
                        ui.ctx(),
                        &block.text,
                        &lang,
                        self.settings.theme == "Dark",
                        self.settings.font_size * 0.9,
                    );
                    crate::design::glass()
                        .fill(if self.settings.theme == "Dark" {
                            Color32::from_rgb(16, 17, 19)
                        } else {
                            Color32::from_gray(242)
                        })
                        .show(ui, |ui| {
                            ui.label(job);
                        });
                }
                _ => {
                    CommonMarkViewer::new().show(ui, &mut self.cache, &block.encode());
                }
            }
        }
    }
}
impl eframe::App for Notebook {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.dirty && self.last_edit.elapsed() > Duration::from_millis(700) {
            self.save();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.create();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::V))
            && arboard::Clipboard::new()
                .ok()
                .and_then(|mut c| c.get_image().ok())
                .is_some()
        {
            self.paste_image(ctx);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.save() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        egui::TopBottomPanel::top("header")
            .frame(
                crate::design::glass()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    crate::design::brand(ui, "Lumenote", "YOUR WRITING SPACE", ACCENT);
                    ui.add_space(16.);
                    if ui
                        .button(if self.current.is_some() {
                            &self.name
                        } else {
                            "Choose a page"
                        })
                        .clicked()
                    {
                        self.rename = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.toggle_value(&mut self.sidebar, "Library");
                        let old = self.settings.theme.clone();
                        egui::ComboBox::from_id_salt("theme")
                            .selected_text(&self.settings.theme)
                            .show_ui(ui, |ui| {
                                for theme in ["Dark", "Light"] {
                                    ui.selectable_value(
                                        &mut self.settings.theme,
                                        theme.into(),
                                        theme,
                                    );
                                }
                            });
                        if old != self.settings.theme {
                            self.theme(ctx);
                        }
                        for mode in ["Preview", "Split", "Markdown", "Pages"] {
                            if crate::design::tab(ui, mode, self.settings.mode == mode, ACCENT)
                                .clicked()
                            {
                                self.set_mode(mode);
                            }
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().slider_width = 160.;
                    for action in [
                        "Bold",
                        "Italic",
                        "Heading",
                        "Bullet",
                        "Task",
                        "Code",
                        "Format cURL",
                    ] {
                        if ui.button(action).clicked() {
                            self.transform(action);
                        }
                    }
                    if ui.button("Paste image").clicked() {
                        self.paste_image(ctx);
                    }
                    if ui.button("History").clicked() {
                        self.history = !self.history;
                    }
                    if ui
                        .add(
                            egui::Slider::new(&mut self.settings.font_size, 12.0..=32.0)
                                .text("Type size"),
                        )
                        .changed()
                    {
                        self.images.clear();
                    }
                });
            });
        if self.sidebar {
            egui::SidePanel::left("library")
                .default_width(236.)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.add_space(12.);
                    if ui
                        .add_sized(
                            [ui.available_width(), 44.],
                            egui::Button::new(
                                RichText::new("+  New page").strong().color(Color32::BLACK),
                            )
                            .fill(ACCENT)
                            .stroke(egui::Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.create();
                    }
                    ui.add_space(12.);
                    ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Find pages…"));
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for path in self.notes.clone() {
                            let title = path
                                .strip_prefix(
                                    self.vault
                                        .as_ref()
                                        .map(|v| v.root.as_path())
                                        .unwrap_or(Path::new("")),
                                )
                                .unwrap_or(&path)
                                .display()
                                .to_string();
                            if title.to_lowercase().contains(&self.filter.to_lowercase())
                                && ui
                                    .selectable_label(
                                        self.current.as_ref() == Some(&path),
                                        title.trim_end_matches(".md"),
                                    )
                                    .clicked()
                            {
                                self.open(path);
                            }
                        }
                        ui.add_space(20.);
                        ui.collapsing("Vault folder", |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.vault_input)
                                    .hint_text("Local folder"),
                            );
                            if ui.button("Open vault").clicked() && self.save() {
                                match Vault::open(Path::new(self.vault_input.trim())) {
                                    Ok(v) => {
                                        self.settings.root = v.root.clone();
                                        self.vault = Some(v);
                                        self.current = None;
                                        self.source.clear();
                                        self.page = Page::default();
                                        self.settings_valid = true;
                                        self.refresh();
                                    }
                                    Err(e) => self.error = Some(e),
                                }
                            }
                            if ui.button("Refresh pages").clicked() {
                                self.refresh();
                            }
                        });
                    });
                });
        }
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{} words", self.word_count));
                ui.separator();
                ui.label(&self.status);
                if self.current.is_some()
                    && ui.button("Move page to .trash").clicked()
                    && self.save()
                    && let (Some(v), Some(path)) = (&self.vault, &self.current)
                {
                    match v.trash(path) {
                        Ok(out) => {
                            self.current = None;
                            self.source.clear();
                            self.page = Page::default();
                            self.status = format!("Recoverable in {}", out.display());
                            self.refresh();
                        }
                        Err(e) => self.error = Some(e),
                    }
                }
            });
        });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(28),
            )
            .show(ctx, |ui| {
                crate::design::atmosphere(ui, ACCENT);
                crate::design::reveal(ui, (self.current.clone(), self.settings.mode.clone()));
                if let Some(error) = self.error.clone() {
                    ui.label(RichText::new(error).color(Color32::from_rgb(220, 148, 110)));
                    if ui.button("Dismiss").clicked() {
                        self.error = None;
                    }
                    ui.separator();
                }
                if self.current.is_none() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(90.);
                        ui.label(RichText::new("A page for whatever comes next.").size(30.));
                        ui.label(
                            "Write a thought, paste a screenshot, or give your code a little room.",
                        );
                    });
                    return;
                }
                ui.style_mut().text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::proportional(self.settings.font_size),
                );
                match self.settings.mode.as_str() {
                    "Pages" => {
                        egui::ScrollArea::vertical()
                            .id_salt("pages-scroll")
                            .show(ui, |ui| {
                                ui.set_max_width(1000.);
                                self.pages_editor(ui);
                            });
                    }
                    "Split" => {
                        ui.columns(2, |columns| {
                            egui::ScrollArea::vertical()
                                .id_salt("source")
                                .show(&mut columns[0], |ui| self.source_editor(ui));
                            egui::ScrollArea::vertical()
                                .id_salt("preview")
                                .show(&mut columns[1], |ui| self.preview(ui));
                        });
                    }
                    "Preview" => {
                        egui::ScrollArea::vertical().show(ui, |ui| self.preview(ui));
                    }
                    _ => {
                        egui::ScrollArea::vertical().show(ui, |ui| self.source_editor(ui));
                    }
                }
            });
        if self.rename {
            egui::Window::new("Page name")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut self.name);
                    ui.horizontal(|ui| {
                        if ui.button("Save name").clicked()
                            && self.save()
                            && let (Some(v), Some(path)) = (&self.vault, &self.current)
                        {
                            match v.rename(path, &self.name) {
                                Ok(path) => {
                                    self.settings.recent = Some(path.clone());
                                    self.current = Some(path);
                                    self.rename = false;
                                    self.refresh();
                                }
                                Err(e) => self.error = Some(e),
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.rename = false;
                        }
                    });
                });
        }
        if self.history {
            egui::Window::new("Page history")
                .default_size([520., 420.])
                .show(ctx, |ui| {
                    ui.label("Restore retains the current version in history before replacing it.");
                    if let (Some(v), Some(path)) = (&self.vault, &self.current) {
                        for version in v.history(path) {
                            if ui
                                .button(version.file_stem().unwrap_or_default().to_string_lossy())
                                .clicked()
                            {
                                self.history_source = std::fs::read_to_string(version).ok();
                            }
                        }
                    }
                    if let Some(text) = self.history_source.clone() {
                        egui::ScrollArea::vertical()
                            .max_height(220.)
                            .show(ui, |ui| {
                                ui.label(&text);
                            });
                        if ui.button("Restore this version").clicked() {
                            self.word_count = text.split_whitespace().count();
                            self.source = text;
                            self.page = Page::parse(&self.source);
                            self.changed();
                            self.history = false;
                        }
                    }
                    if ui.button("Close").clicked() {
                        self.history = false;
                    }
                });
        }
        ctx.request_repaint_after(Duration::from_millis(200));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save();
    }
}
