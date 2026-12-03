use crate::model::{brand, FitMode, PuppetMode, TemplateParams, ThemeColors};

#[derive(Debug, Clone)]
pub struct TemplateSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub dur: f64,
    pub fields: &'static [&'static str],
    pub bg: &'static str,
    pub sub_label: Option<&'static str>,
    pub data_label: Option<&'static str>,
    pub data_hint: Option<&'static str>,
    pub color_labels: [&'static str; 4],
    pub default_colors: [&'static str; 4], // [bg, head, hl, sm]
    pub skin: bool,
    pub desc: &'static str,
}

impl TemplateSpec {
    pub fn has(&self, f: &str) -> bool {
        self.fields.contains(&f)
    }
}

pub const TEMPLATE_SPECS: &[TemplateSpec] = &[
    TemplateSpec {
        id: "head",
        name: "Headline reveal",
        dur: 5.0,
        fields: &["head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "lower",
        name: "Lower third",
        dur: 5.0,
        fields: &["head", "sub"],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "banner",
        name: "Breaking banner",
        dur: 5.0,
        fields: &["tag", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "num",
        name: "Number count-up",
        dur: 5.0,
        fields: &["num", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "sting",
        name: "Logo sting",
        dur: 3.5,
        fields: &[],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "pageturn",
        name: "Page turn reveal",
        dur: 5.0,
        fields: &["photo"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "trans",
        name: "Scene transition",
        dur: 1.2,
        fields: &[],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "quote",
        name: "Quote reveal",
        dur: 6.5,
        fields: &["head", "sub"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "ticker",
        name: "News ticker",
        dur: 8.0,
        fields: &["tag", "head"],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "recap",
        name: "Weekly recap intro",
        dur: 5.0,
        fields: &["tag", "num", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "ytrecap",
        name: "YouTube recap intro",
        dur: 6.0,
        fields: &["tag", "num", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "ytexplain",
        name: "YouTube explainer intro",
        dur: 6.0,
        fields: &["tag", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: ["#C8F23A", "#0A0A0C", "#1E1E22", "#0A0A0C"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "spin",
        name: "Rotating logo",
        dur: 4.0,
        fields: &[],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "chartline",
        name: "Line graph",
        dur: 7.0,
        fields: &["tag", "head", "sub", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Graph data"),
        data_hint: Some("One row per line: label, value. Up to 12 rows."),
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "chartbar",
        name: "Bar graph",
        dur: 6.5,
        fields: &["tag", "head", "sub", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Graph data"),
        data_hint: Some("One row per line: label, value. Up to 12 rows."),
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "chartdonut",
        name: "Donut graph",
        dur: 6.0,
        fields: &["tag", "head", "sub", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Graph data"),
        data_hint: Some("One row per line: label, value. Up to 12 rows."),
        color_labels: ["Background", "Text", "Highlight and accents", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "newspaper",
        name: "Newspaper headline highlight",
        dur: 7.0,
        fields: &["tag", "head", "sub", "photo"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Newspaper page", "Highlighter", "Ink on the page"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#0A0A0C"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "newshl",
        name: "Newspaper text highlight",
        dur: 8.0,
        fields: &["tag", "head", "data", "photo"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Article body text"),
        data_hint: Some("Put *stars* around the phrases the highlighter should sweep over."),
        color_labels: ["Background", "Newspaper page", "Highlighter", "Ink on the page"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#0A0A0C"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "map",
        name: "Map location highlight",
        dur: 8.0,
        fields: &["tag", "head", "sub", "preset", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Locations"),
        data_hint: Some("Format: Place, latitude, longitude. First line is zoom target."),
        color_labels: ["Background", "Map dots", "Location highlight", "Small text"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#7A7D88"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "scroll",
        name: "Phone scrolling feed",
        dur: 10.5,
        fields: &["tag", "head", "sub", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Post headlines"),
        data_hint: Some("One post per line, shown as brand cards in the feed. Use *stars* to highlight."),
        color_labels: ["Background", "Headline text", "Accent (likes, sleeve)", "Skin tone"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#A06A44"],
        skin: true,
        desc: "",
    },
    TemplateSpec {
        id: "kinword",
        name: "Kinetic words (cycle)",
        dur: 3.6,
        fields: &["data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Words"),
        data_hint: Some("One word or short phrase per line."),
        color_labels: ["Background", "Text and frames", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "kinchips",
        name: "Word chips (picker)",
        dur: 4.2,
        fields: &["data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Words"),
        data_hint: Some("One word per line, up to 8."),
        color_labels: ["Background", "Text and frames", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "kinfall",
        name: "Falling letters",
        dur: 3.2,
        fields: &["head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text and frames", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "pixpost",
        name: "Pixel reveal to post",
        dur: 6.4,
        fields: &["sub", "photo"],
        bg: "brand",
        sub_label: Some("Account name"),
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text and frames", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "card",
        name: "Solid card",
        dur: 5.0,
        fields: &[],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Secondary"],
        default_colors: ["#0A0A0C", "#F2F5EA", "#C8F23A", "#2C2C32"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "logobug",
        name: "Logo tag (corner)",
        dur: 8.0,
        fields: &[],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "storytitle",
        name: "Story title (weekly)",
        dur: 2.6,
        fields: &["tag", "num", "head", "sub"],
        bg: "brand",
        sub_label: Some("Total stories, like \"of 8\""),
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "weeklyintro",
        name: "Weekly intro (episode)",
        dur: 5.5,
        fields: &["tag", "num", "head", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Top stories"),
        data_hint: Some("One per line, up to 5."),
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "divider",
        name: "Section divider (weekly)",
        dur: 1.5,
        fields: &["num", "head"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "chapter",
        name: "Chapter heading (Tech Talks)",
        dur: 3.2,
        fields: &["tag", "num", "head", "sub"],
        bg: "brand",
        sub_label: Some("Total chapters, like \"of 6\""),
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#F2F5EA", "#0A0A0C", "#2C2C32", "#C8F23A"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "sourcetag",
        name: "Source label (overlay)",
        dur: 3.0,
        fields: &["sub"],
        bg: "clear",
        sub_label: Some("Source name"),
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "endcard",
        name: "End card (call to action)",
        dur: 4.5,
        fields: &["head", "sub", "data"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Buttons"),
        data_hint: Some("One per line, up to 4."),
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#3A6080"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "callouts",
        name: "Callouts on an object (Tech Talks)",
        dur: 6.5,
        fields: &["head", "data", "photo"],
        bg: "brand",
        sub_label: None,
        data_label: Some("Labels"),
        data_hint: Some("One label per line, up to 5. A cut-out PNG works best."),
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#F2F5EA", "#0A0A0C", "#2C2C32", "#C8F23A"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "quotecard",
        name: "Quote card (Tech Talks)",
        dur: 5.0,
        fields: &["head", "sub"],
        bg: "brand",
        sub_label: Some("Attribution"),
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Soft accent"],
        default_colors: ["#F2F5EA", "#0A0A0C", "#2C2C32", "#C8F23A"],
        skin: false,
        desc: "",
    },
    TemplateSpec {
        id: "unfold",
        name: "Folded paper unfold reveal",
        dur: 4.8,
        fields: &["photo"],
        bg: "brand",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Secondary"],
        default_colors: ["#111113", "#F2F5EA", "#C8F23A", "#2C2C32"],
        skin: false,
        desc: "3D folded paper unfold reveal animation.",
    },
    TemplateSpec {
        id: "crumple",
        name: "Crumpled paper image reveal",
        dur: 5.0,
        fields: &["photo"],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "Uncrumple from a wadded paper ball into a flat image.",
    },
    TemplateSpec {
        id: "puppet",
        name: "Puppet pin warp",
        dur: 5.0,
        fields: &["photo"],
        bg: "clear",
        sub_label: None,
        data_label: None,
        data_hint: None,
        color_labels: ["Background", "Text", "Accent", "Secondary"],
        default_colors: [brand::DEEP, brand::PAPER, brand::LIME, brand::MUTED],
        skin: false,
        desc: "Place pins on joints or parts and animate them smoothly with keyframes.",
    },
];

pub fn find_spec(id: &str) -> &'static TemplateSpec {
    TEMPLATE_SPECS
        .iter()
        .find(|s| s.id == id)
        .unwrap_or(&TEMPLATE_SPECS[0])
}

pub fn new_template_params(id: &str) -> TemplateParams {
    let spec = find_spec(id);
    let mut p = TemplateParams {
        tpl: spec.id.to_string(),
        bgm: spec.bg.to_string(),
        ..Default::default()
    };

    match id {
        "head" => {
            p.head = "The chip that makes your phone *last two days*".into();
        }
        "lower" => {
            p.head = "Aisha Bello".into();
            p.sub = "Hardware editor".into();
        }
        "banner" => {
            p.tag = "Breaking".into();
            p.head = "Self-driving taxis are now *live in three new cities*".into();
        }
        "num" => {
            p.num = "4×".into();
            p.head = "Faster local AI on a laptop".into();
        }
        "pageturn" => {
            p.speed = "normal".into();
            p.direction = "right".into();
            p.shadow = 80.0;
            p.paper_color = "cream".into();
        }
        "trans" => {
            p.style = "fade".into();
            p.dir = "center".into();
            p.color = "#000000".into();
            p.easing = "smooth".into();
        }
        "quote" => {
            p.head = "The best technology disappears. You stop noticing it and start noticing what it lets you do.".into();
            p.sub = "Name Surname, role".into();
        }
        "ticker" => {
            p.tag = "Live".into();
            p.head = "AI that runs on your phone • Foldables get thinner • A new charging standard arrives".into();
        }
        "recap" | "ytrecap" => {
            p.tag = "Weekly recap".into();
            p.num = "42".into();
            p.head = "The week in tech, *unwound*".into();
        }
        "ytexplain" => {
            p.tag = "Explained".into();
            p.head = "Is AI taking *this job?*".into();
        }
        "chartline" => {
            p.tag = "Sample data".into();
            p.head = "Phone battery life, *hours* per charge".into();
            p.sub = "Source: add your source".into();
            p.data = "2020, 14\n2021, 17\n2022, 21\n2023, 26\n2024, 33\n2025, 41".into();
        }
        "chartbar" => {
            p.tag = "Sample data".into();
            p.head = "Market share by *brand*".into();
            p.sub = "Source: add your source".into();
            p.data = "Brand A, 34%\nBrand B, 27%\nBrand C, 19%\nBrand D, 12%\nOthers, 8%".into();
        }
        "chartdonut" => {
            p.tag = "Sample data".into();
            p.head = "Where the *screen time* goes".into();
            p.sub = "Source: add your source".into();
            p.data = "Video, 46\nSocial, 28\nGames, 16\nOther, 10".into();
        }
        "newspaper" => {
            p.tag = "Technology".into();
            p.head = "The phone that *finally lasts* two full days".into();
            p.sub = "Daily edition · Sample story".into();
        }
        "newshl" => {
            p.tag = "Sample text".into();
            p.head = "One cable to *charge everything*".into();
            p.data = "The new standard lets *one cable* power a laptop, a phone and headphones at *full speed*, and the first devices that use it are expected to arrive *early next year*.".into();
        }
        "map" => {
            p.tag = "Location".into();
            p.head = "Where it *all started*".into();
            p.sub = "Add a caption about this place".into();
            p.data = "Cupertino, California, 37.32, -122.03\nTokyo, Japan, 35.68, 139.69".into();
        }
        "scroll" => {
            p.tag = "Social".into();
            p.head = "Your feed, *unwound*".into();
            p.sub = "Scroll the stories that matter".into();
            p.data = "The chip that makes your phone *last two days*\nWhy it matters: *fewer chargers*, fewer bricks\nWhat’s next: first devices ship in *spring*".into();
        }
        "kinword" => {
            p.data = "Explore\nLearn\nUnwind".into();
        }
        "kinchips" => {
            p.data = "Discover\nUnderstand\nShare".into();
        }
        "kinfall" => {
            p.head = "Unwind".into();
        }
        "pixpost" => {
            p.sub = "techunwind".into();
        }
        "storytitle" => {
            p.tag = "AI".into();
            p.num = "3".into();
            p.sub = "of 8".into();
            p.head = "The chip that *lasts two days*".into();
        }
        "weeklyintro" => {
            p.tag = "8 Nov 2026".into();
            p.num = "42".into();
            p.head = "The week in tech, *unwound*".into();
            p.data = "AI stocks wobble\nA new iOS beta\nA critical PHP flaw\nThis week’s gadgets".into();
        }
        "divider" => {
            p.num = "2".into();
            p.head = "Gadgets".into();
        }
        "chapter" => {
            p.tag = "Episode 12".into();
            p.num = "2".into();
            p.sub = "of 6".into();
            p.head = "How the *chips* actually work".into();
        }
        "sourcetag" => {
            p.sub = "Reuters".into();
        }
        "endcard" => {
            p.head = "Daily tech, explained.".into();
            p.sub = "@techunwind".into();
            p.data = "Follow\nShare\nSave".into();
        }
        "callouts" => {
            p.head = "Inside the phone".into();
            p.data = "Chip\nBattery\nCamera\nDisplay".into();
        }
        "quotecard" => {
            p.head = "The best technology *disappears* into your day.".into();
            p.sub = "Name Surname, role".into();
        }
        "unfold" => {
            p.style = "trifold".into();
            p.dir = "horizontal".into();
            p.speed = "normal".into();
            p.crease = 65.0;
            p.depth = 45.0;
            p.shadow = 75.0;
            p.paper = "cream".into();
            p.desk = "brand".into();
        }
        "crumple" => {
            p.speed = "normal".into();
            p.wrinkle = 70.0;
            p.shadow = 60.0;
            p.paper_bg = "brand".into();
        }
        "puppet" => {
            p.fit = Some(FitMode::Contain);
            p.grid_size = 16;
            p.stiffness = 2.2;
            p.show_mesh = true;
            p.show_pins = true;
            p.pin_speed = 1.0;
            p.pin_loop = false;
            p.auto_key = true;
            p.puppet_mode = PuppetMode::Place;
        }
        _ => {}
    }
    p
}

pub fn theme_colors(p: &TemplateParams) -> ThemeColors {
    let spec = find_spec(&p.tpl);
    ThemeColors {
        bg: p.col.get("bg").cloned().unwrap_or_else(|| spec.default_colors[0].to_string()),
        head: p.col.get("head").cloned().unwrap_or_else(|| spec.default_colors[1].to_string()),
        hl: p.col.get("hl").cloned().unwrap_or_else(|| spec.default_colors[2].to_string()),
        sm: p.col.get("sm").cloned().unwrap_or_else(|| spec.default_colors[3].to_string()),
    }
}
