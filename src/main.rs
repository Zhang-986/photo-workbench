#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod photos;

use futures_util::StreamExt;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct Photo {
    path: PathBuf,
    thumbnail: Option<Arc<RenderImage>>,
    dimensions: (u32, u32),
    error: Option<String>,
}

struct Workbench {
    photos: Vec<Photo>,
    selected: Option<usize>,
    preview: Option<Arc<RenderImage>>,
    importing: bool,
    loading: bool,
    message: String,
    decode_gate: Arc<Mutex<()>>,
}

fn render_image(mut bitmap: image::RgbaImage) -> Arc<RenderImage> {
    for pixel in bitmap.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(bitmap)]))
}

impl Workbench {
    fn new() -> Self {
        Self {
            photos: vec![],
            selected: None,
            preview: None,
            importing: false,
            loading: false,
            message: "JPG、PNG · 原片不改动".into(),
            decode_gate: Arc::new(Mutex::new(())),
        }
    }

    fn choose(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("添加照片".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await {
                let _ = this.update(cx, |this, cx| this.import(paths, cx));
            }
        })
        .detach();
    }

    fn import(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        self.importing = true;
        self.message = "正在读取照片…".into();
        let existing = self
            .photos
            .iter()
            .map(|photo| photo.path.clone())
            .collect::<Vec<_>>();
        let gate = self.decode_gate.clone();
        let (sender, mut receiver) = futures_channel::mpsc::unbounded();
        std::thread::spawn(move || {
            let (paths, skipped) = photos::collect(paths, &existing);
            for path in paths {
                if sender.is_closed() {
                    break;
                }
                let result = {
                    let _guard = gate.lock().unwrap_or_else(|e| e.into_inner());
                    photos::decode(&path, 160)
                };
                let photo = match result {
                    Ok((bitmap, dimensions)) => Photo {
                        path,
                        thumbnail: Some(render_image(bitmap)),
                        dimensions,
                        error: None,
                    },
                    Err(error) => Photo {
                        path,
                        thumbnail: None,
                        dimensions: (0, 0),
                        error: Some(error),
                    },
                };
                if sender.unbounded_send((Some(photo), 0)).is_err() {
                    break;
                }
            }
            let _ = sender.unbounded_send((None, skipped));
        });
        cx.spawn(async move |this, cx| {
            while let Some((photo, skipped)) = receiver.next().await {
                if this
                    .update(cx, |this, cx| {
                        if let Some(photo) = photo {
                            this.photos.push(photo);
                            if this.selected.is_none() {
                                this.select(0, cx);
                            }
                            this.message = format!("已读取 {} 张", this.photos.len());
                        } else {
                            this.importing = false;
                            this.message = if skipped == 0 {
                                "JPG、PNG · 原片不改动".into()
                            } else {
                                format!("跳过 {skipped} 项 · 支持 JPG、PNG，最多 200 张")
                            };
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.loading || self.selected == Some(index) {
            return;
        }
        self.selected = Some(index);
        if let Some(previous) = self.preview.take() {
            cx.drop_image(previous, None);
        }
        if self.photos[index].error.is_some() {
            cx.notify();
            return;
        }
        self.loading = true;
        let path = self.photos[index].path.clone();
        let gate = self.decode_gate.clone();
        let job = cx.background_executor().spawn(async move {
            let _guard = gate.lock().unwrap_or_else(|e| e.into_inner());
            photos::decode(&path, 1800).map(|(bitmap, _)| render_image(bitmap))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(preview) => this.preview = Some(preview),
                    Err(error) => this.photos[index].error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let photo = &self.photos[index];
        let selected = self.selected == Some(index);
        let name = photo
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        div()
            .id(index)
            .h(px(92.))
            .w_full()
            .px(px(12.))
            .py(px(8.))
            .cursor_pointer()
            .bg(rgb(if selected { 0xe5eaf0 } else { 0xf5f5f4 }))
            .hover(|style| style.bg(rgb(0xeceeed)))
            .on_click(cx.listener(move |this, _, _, cx| this.select(index, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h_full()
                    .child(
                        div()
                            .w(px(88.))
                            .h(px(68.))
                            .flex_shrink_0()
                            .bg(rgb(0xe6e6e3))
                            .flex()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .children(
                                photo.thumbnail.clone().map(|image| {
                                    img(image).size_full().object_fit(ObjectFit::Contain)
                                }),
                            )
                            .when(photo.error.is_some(), |el| el.child("无法读取")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(div().text_size(px(13.)).truncate().child(name))
                            .child(div().text_size(px(13.)).text_color(rgb(0x686e76)).child(
                                if photo.error.is_some() {
                                    "无法读取".into()
                                } else {
                                    format!("{} × {}", photo.dimensions.0, photo.dimensions.1)
                                },
                            )),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if let Some(preview) = self.preview.clone() {
            div()
                .size_full()
                .p(px(32.))
                .child(img(preview).size_full().object_fit(ObjectFit::Contain))
                .into_any_element()
        } else {
            let label = if self.loading {
                "正在打开…".to_owned()
            } else if let Some(index) = self.selected {
                self.photos[index].error.clone().unwrap_or_default()
            } else {
                "把照片拖到这里".into()
            };
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(16.))
                .child(
                    div()
                        .w(px(64.))
                        .h(px(48.))
                        .border_1()
                        .border_color(rgb(0xb1b6bc))
                        .rounded(px(3.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(24.))
                        .text_color(rgb(0x8b929b))
                        .child("+"),
                )
                .child(
                    div()
                        .text_size(px(18.))
                        .text_color(rgb(0x616974))
                        .child(label),
                )
                .into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xfafaf9))
            .text_color(rgb(0x252b33))
            .font_family("Microsoft YaHei UI")
            .text_size(px(14.))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.import(paths.paths().to_vec(), cx)
            }))
            .child(
                div()
                    .h(px(64.))
                    .flex_shrink_0()
                    .px(px(24.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(0xe0e2e4))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("照片"),
                    )
                    .child(
                        div()
                            .id("import")
                            .px(px(18.))
                            .py(px(9.))
                            .rounded(px(5.))
                            .bg(rgb(if self.importing { 0x66798f } else { 0x305f8e }))
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0x254d76)))
                            .on_click(cx.listener(|this, _, _, cx| this.choose(cx)))
                            .child(if self.importing {
                                "读取中…"
                            } else {
                                "添加照片"
                            }),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!self.photos.is_empty(), |el| {
                        el.child(
                            div()
                                .w(px(280.))
                                .flex_shrink_0()
                                .bg(rgb(0xf5f5f4))
                                .border_r_1()
                                .border_color(rgb(0xe0e2e4))
                                .child(
                                    uniform_list(
                                        "photos",
                                        self.photos.len(),
                                        cx.processor(
                                            |this, range: std::ops::Range<usize>, _, cx| {
                                                range
                                                    .map(|index| this.row(index, cx))
                                                    .collect::<Vec<_>>()
                                            },
                                        ),
                                    )
                                    .h_full(),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .bg(rgb(0xeeeeec))
                            .child(content),
                    ),
            )
            .child(
                div()
                    .h(px(38.))
                    .flex_shrink_0()
                    .px(px(20.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_t_1()
                    .border_color(rgb(0xe0e2e4))
                    .text_size(px(13.))
                    .text_color(rgb(0x686e76))
                    .child(self.message.clone())
                    .child(if self.photos.is_empty() {
                        String::new()
                    } else {
                        format!("{} 张", self.photos.len())
                    }),
            )
    }
}

fn main() {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1080.), px(740.)),
                cx,
            ))),
            window_min_size: Some(size(px(760.), px(500.))),
            titlebar: Some(TitlebarOptions {
                title: Some("照片工作台".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|cx| {
                let mut workbench = Workbench::new();
                if !paths.is_empty() {
                    workbench.import(paths, cx);
                }
                workbench
            })
        })
        .expect("无法创建照片工作台窗口");
        cx.activate(true);
    });
}
