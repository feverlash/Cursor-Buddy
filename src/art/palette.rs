#![allow(dead_code, unused_imports)]
use crate::wpf::Brush;
#[derive(Clone, Debug)]
pub struct Palette { pub fur: Brush, pub outline: Brush, pub eye: Brush, pub detail: Brush, pub stripe: Option<Brush>, pub white: Option<Brush>, pub pupil: Option<Brush>, pub nose: Option<Brush>, pub inner_ear: Option<Brush> }
impl Default for Palette { fn default() -> Self { Self { fur: Brush::black(), outline: Brush::white(), eye: Brush::white(), detail: Brush::black(), stripe: None, white: None, pupil: None, nose: None, inner_ear: None } } }
fn p(fur: &str, outline: &str, eye: &str, detail: &str, stripe: Option<&str>) -> Palette { Palette { fur: Brush::solid(fur), outline: Brush::solid(outline), eye: Brush::solid(eye), detail: Brush::solid(detail), stripe: stripe.map(Brush::solid), white: None, pupil: None, nose: None, inner_ear: None } }
fn ginger() -> Palette { let mut pal = p("#E2954C", "#6E4A33", "#B98B3E", "#B8783C", None); pal.white = Some(Brush::solid("#FFFBF4")); pal.pupil = Some(Brush::solid("#2A1C16")); pal.nose = Some(Brush::solid("#EE8E8E")); pal.inner_ear = Some(Brush::solid("#F3B9AC")); pal }
pub fn get_palette(name: &str) -> Palette { match name {
    "KING MAN" => p("#97CA56", "#F7F7F3", "#231F20", "#8A5A2A", None),
    "BABII" => p("#BADBAB", "#F7F7F3", "#231F20", "#7FA872", None),
    "POLCASAN" => p("#FFFFFF", "#27384A", "#231F20", "#9AA6B2", None),
    "MR. SATURNWORLD" => p("#8ACFEC", "#F7F7F3", "#231F20", "#5C8FA8", None),
    "PAODY" => p("#FFFFFF", "#8C3547", "#231F20", "#B9A9AC", None),
    "PERMPOON" => p("#12B8BA", "#F7F7F3", "#231F20", "#0B8C90", None),
    "TOMAFOX" => p("#EF3A47", "#F7F7F3", "#231F20", "#B5483A", None),
    "JAIDEE" => p("#FFC22E", "#F7F7F3", "#231F20", "#C98A1E", None),
    "AVOCEAN" => p("#C3E4BE", "#F7F7F3", "#231F20", "#4C8F5E", None),
    "YUZU MUMU" => p("#F27434", "#F7F7F3", "#231F20", "#7A3C1C", None),
    "LOOK KHUNNOO" => p("#9E9E9E", "#F7F7F3", "#231F20", "#6E6E70", None),
    "SAMRUAY" => p("#101011", "#F7F7F3", "#231F20", "#5A5658", None),
    "NONG NOOONG" => p("#F04E23", "#F7F7F3", "#231F20", "#B98F78", None),
    "DOMIIA" => p("#C21F2F", "#F7F7F3", "#050505", "#77777C", None),
    "WESLEY" => p("#59738F", "#F7F7F3", "#3F2B26", "#3C5068", None),
    "JUMMO" => p("#034F71", "#F7F7F3", "#231F20", "#4A6E80", None),
    "GUINZLY" => p("#4B352A", "#F7F7F3", "#8F2D31", "#85766D", None),
    "MOMO" => p("#FFFFFF", "#4B3A78", "#231F20", "#A9AEC0", None),
    "CERI" => p("#FFDC42", "#F7F7F3", "#231F20", "#C99A1E", None),
    "REXXA" => p("#6FC1BC", "#F7F7F3", "#5B3D2B", "#4F9C98", None),
    "PONPON" => p("#8D5637", "#F7F7F3", "#1F4C9A", "#6B3A1E", None),
    "TING TING" => p("#FFFFFF", "#8A6650", "#503630", "#D9AFC4", None),
    "LUME" => p("#DD6924", "#F7F7F3", "#5E0F13", "#7A3A22", None),
    "MUVMUV" => p("#FFFFFF", "#C2743A", "#231F20", "#E0C3A8", None),
    "LUNAR" => p("#FBF7F4", "#2E9DAA", "#231F20", "#6B7477", None),
    "ANY" => p("#FFFCEB", "#C488AB", "#231F20", "#D9A6C3", None),
    "VIMMY" => p("#F7ECE0", "#7A5140", "#231F20", "#B08E7C", None),
    "JEWEL" => p("#FFFFFF", "#8E4A52", "#6F4733", "#D9C3C5", None),
    "METAA" => p("#777674", "#F7F7F3", "#231F20", "#5A5958", None),
    "NILKNHAKE" => p("#F7F1EF", "#4A5A70", "#231F20", "#B9A9A8", None),
    "SMYLE" => p("#D3E9F2", "#F7F7F3", "#231F20", "#5F8CA6", None),
    "NEONA" => p("#F9B4CB", "#F7F7F3", "#231F20", "#C97F9E", None),
    "SMYLE-NEONA" => p("#F9B4CB", "#F7F7F3", "#231F20", "#C97F9E", None),
    "RENJIN" => p("#1F2B4B", "#F7F7F3", "#231F20", "#4B4B50", None),
    "LYKYOU" => p("#BDBDBF", "#303138", "#FFC20E", "#8E8E93", None),
    "FLAREY" => p("#FFFFFF", "#4A4448", "#231F20", "#B9B7BA", None),
    "Cat Black" => p("#060606", "#F7F7F3", "#EDB137", "#3C3C3C", None),
    "Cat Orange" => ginger(),
    _ => ginger(), } }
