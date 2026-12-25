use rune::{Color, El, Icon, icon};

static SHAPE: Icon = Icon {
    name: "polypary",
    view: 96.0,
    body: r#"<path d="M24 0h48v48H24zM0 96V48a48 48 0 0 1 48 48zM96 96V48a48 48 0 0 0-48 48z" fill="currentColor"/>"#,
};

pub fn logo(size: f32, color: Color) -> El {
    icon(&SHAPE, size).color(color).a11y_hidden()
}
