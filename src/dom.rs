use wasm_bindgen::prelude::*;
use web_sys::{Event, HtmlElement};

pub fn window() -> web_sys::Window {
    web_sys::window().unwrap_throw()
}

pub fn el(id: &str) -> HtmlElement {
    window()
        .document()
        .unwrap_throw()
        .get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("Thiếu phần tử #{id}")))
        .unchecked_into()
}

pub fn value(id: &str) -> String {
    field_value(&el(id))
}

pub fn field_value(field: &web_sys::Element) -> String {
    if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
        input.value()
    } else if let Some(select) = field.dyn_ref::<web_sys::HtmlSelectElement>() {
        select.value()
    } else {
        field
            .unchecked_ref::<web_sys::HtmlTextAreaElement>()
            .value()
    }
}

pub fn set_value(id: &str, new_value: &str) {
    let field = el(id);
    if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
        input.set_value(new_value);
    } else if let Some(select) = field.dyn_ref::<web_sys::HtmlSelectElement>() {
        select.set_value(new_value);
    } else {
        field
            .unchecked_ref::<web_sys::HtmlTextAreaElement>()
            .set_value(new_value);
    }
}

pub fn num(id: &str) -> f64 {
    value(id)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or_default()
}

pub fn text(id: &str, content: impl AsRef<str>) {
    el(id).set_text_content(Some(content.as_ref()));
}

/// One listener per control, kept for the page's lifetime. Dynamic rows use delegation.
pub fn on(id: &str, event: &str, handler: impl FnMut(Event) + 'static) {
    let callback = Closure::<dyn FnMut(Event)>::new(handler);
    el(id)
        .add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())
        .unwrap_throw();
    callback.forget();
}

pub fn closest(event: &Event, selector: &str) -> Option<web_sys::Element> {
    event
        .target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest(selector)
        .ok()?
}

pub fn data(event: &Event, key: &str) -> Option<String> {
    let attribute = format!("data-{key}");
    closest(event, &format!("[{attribute}]"))?.get_attribute(&attribute)
}

/// Cache the three vi-VN formatters used in the interface, including CLDR rounding.
pub fn fmt(n: f64, digits: usize) -> String {
    use js_sys::{Array, Intl::NumberFormat, Object, Reflect};
    thread_local! {
        static FORMATS: [NumberFormat; 3] = std::array::from_fn(|i| {
            let opts = Object::new();
            Reflect::set(&opts, &"maximumFractionDigits".into(), &(i as u32).into()).unwrap_throw();
            NumberFormat::new(&Array::of1(&"vi-VN".into()), &opts)
        });
    }
    FORMATS.with(|formats| {
        formats[digits]
            .format()
            .call1(&JsValue::UNDEFINED, &n.into())
            .unwrap_throw()
            .as_string()
            .unwrap_throw()
    })
}

pub fn vnd(amount: f64) -> String {
    // Math.round rounds halfway values toward +infinity, including losses.
    let rounded = js_sys::Math::round(amount);
    let whole = if rounded == 0.0 { 0.0 } else { rounded };
    let localized = js_sys::Number::from(whole).to_locale_string("vi-VN");
    format!("{}₫", String::from(localized))
}
