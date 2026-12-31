use crate::{dom::*, promotion};
use wasm_bindgen::prelude::*;

fn render() {
    let target = num("target");
    let p = promotion(num("base"), num("pct"), num("extra"), target);
    text("final", vnd(p.price));
    text("save", vnd(p.saved));
    text("off", format!("{}%", fmt(p.percent, 1)));
    let guide = match p.required {
        Some(pct) if pct >= 0. => format!(
            "Để bán với giá {}, bạn cần giảm khoảng {}% (chưa tính khoản giảm thêm).",
            vnd(target),
            fmt(pct, 1)
        ),
        Some(_) => "Giá muốn bán cao hơn giá gốc — không cần giảm!".to_owned(),
        None => "Nhập \"giá muốn bán\" để biết cần giảm bao nhiêu %.".to_owned(),
    };
    text("reverse", guide);
}

#[wasm_bindgen(start)]
pub fn start() {
    on("app", "input", |_| render());
    on("app", "click", |event| {
        if let Some(percent) = data(&event, "p") {
            set_value("pct", &percent);
            render();
        }
    });
    render();
}
