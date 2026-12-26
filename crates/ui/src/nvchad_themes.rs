//! Curated dark themes from NvChad Base46 v3.0.
//!
//! Base16 values are kept in their canonical base00 through base0F order.
//! Terminal colors use Base46's own mapping, while editor syntax follows its
//! syntax integration. Surface and accent colors come from each Base30 table.

use crate::layout::{
    AccentTokens, AnsiPalette, BorderTokens, SemanticTokens, SurfaceTokens, SyntaxTokens,
    TextTokens, ThemeTokens,
};

struct Base30 {
    darker_black: &'static str,
    black: &'static str,
    black2: &'static str,
    one_bg: &'static str,
    one_bg2: &'static str,
    grey: &'static str,
    grey_fg2: &'static str,
    light_grey: &'static str,
    red: &'static str,
    green: &'static str,
    nord_blue: &'static str,
    blue: &'static str,
    yellow: &'static str,
    orange: &'static str,
    line: &'static str,
    lightbg: &'static str,
}

struct ThemeDefinition {
    name: &'static str,
    base30: Base30,
    base16: [&'static str; 16],
}

const THEMES: &[ThemeDefinition] = &[
    ThemeDefinition {
        name: "OneDark",
        base30: Base30 {
            darker_black: "#1b1f27",
            black: "#1e222a",
            black2: "#252931",
            one_bg: "#282c34",
            one_bg2: "#353b45",
            grey: "#42464e",
            grey_fg2: "#6f737b",
            light_grey: "#6f737b",
            red: "#e06c75",
            green: "#98c379",
            nord_blue: "#81A1C1",
            blue: "#61afef",
            yellow: "#e7c787",
            orange: "#fca2aa",
            line: "#31353d",
            lightbg: "#2d3139",
        },
        base16: [
            "#1e222a", "#353b45", "#3e4451", "#545862", "#565c64", "#abb2bf", "#b6bdca", "#c8ccd4",
            "#e06c75", "#d19a66", "#e5c07b", "#98c379", "#56b6c2", "#61afef", "#c678dd", "#be5046",
        ],
    },
    ThemeDefinition {
        name: "Catppuccin",
        base30: Base30 {
            darker_black: "#191828",
            black: "#1E1D2D",
            black2: "#252434",
            one_bg: "#2d2c3c",
            one_bg2: "#363545",
            grey: "#474656",
            grey_fg2: "#555464",
            light_grey: "#605f6f",
            red: "#F38BA8",
            green: "#ABE9B3",
            nord_blue: "#8bc2f0",
            blue: "#89B4FA",
            yellow: "#FAE3B0",
            orange: "#F8BD96",
            line: "#383747",
            lightbg: "#2f2e3e",
        },
        base16: [
            "#1E1D2D", "#282737", "#2f2e3e", "#383747", "#414050", "#bfc6d4", "#ccd3e1", "#D9E0EE",
            "#F38BA8", "#F8BD96", "#FAE3B0", "#ABE9B3", "#89DCEB", "#89B4FA", "#CBA6F7", "#F38BA8",
        ],
    },
    ThemeDefinition {
        name: "Everforest",
        base30: Base30 {
            darker_black: "#272f35",
            black: "#2b3339",
            black2: "#323a40",
            one_bg: "#363e44",
            one_bg2: "#363e44",
            grey: "#4e565c",
            grey_fg2: "#626a70",
            light_grey: "#656d73",
            red: "#e67e80",
            green: "#83c092",
            nord_blue: "#78b4ac",
            blue: "#7393b3",
            yellow: "#dbbc7f",
            orange: "#e69875",
            line: "#3a4248",
            lightbg: "#3d454b",
        },
        base16: [
            "#2b3339", "#323c41", "#3a4248", "#424a50", "#4a5258", "#d3c6aa", "#ddd0b4", "#e7dabe",
            "#7fbbb3", "#d699b6", "#83c092", "#dbbc7f", "#e69875", "#a7c080", "#e67e80", "#d699b6",
        ],
    },
    ThemeDefinition {
        name: "GruvChad",
        base30: Base30 {
            darker_black: "#1a1d1e",
            black: "#1e2122",
            black2: "#242728",
            one_bg: "#282b2c",
            one_bg2: "#393c3d",
            grey: "#484b4c",
            grey_fg2: "#545758",
            light_grey: "#606364",
            red: "#ec6b64",
            green: "#89b482",
            nord_blue: "#6f8faf",
            blue: "#6d8dad",
            yellow: "#d6b676",
            orange: "#e78a4e",
            line: "#323536",
            lightbg: "#2d3031",
        },
        base16: [
            "#1e2122", "#2c2f30", "#36393a", "#404344", "#d4be98", "#c0b196", "#c3b499", "#c7b89d",
            "#ec6b64", "#e78a4e", "#e0c080", "#a9b665", "#86b17f", "#7daea3", "#d3869b", "#d65d0e",
        ],
    },
    ThemeDefinition {
        name: "Kanagawa",
        base30: Base30 {
            darker_black: "#191922",
            black: "#1F1F28",
            black2: "#25252e",
            one_bg: "#272730",
            one_bg2: "#2f2f38",
            grey: "#43434c",
            grey_fg2: "#53535c",
            light_grey: "#5c5c65",
            red: "#d8616b",
            green: "#98BB6C",
            nord_blue: "#7E9CD8",
            blue: "#7FB4CA",
            yellow: "#FF9E3B",
            orange: "#fa9b61",
            line: "#31313a",
            lightbg: "#33333c",
        },
        base16: [
            "#1f1f28", "#2a2a37", "#223249", "#363646", "#4c4c55", "#c8c3a6", "#d2cdb0", "#DCD7BA",
            "#d8616b", "#ffa066", "#dca561", "#98bb6c", "#7fb4ca", "#7e9cd8", "#9c86bf", "#d8616b",
        ],
    },
    ThemeDefinition {
        name: "Tokyo Night",
        base30: Base30 {
            darker_black: "#16161e",
            black: "#1a1b26",
            black2: "#1f2336",
            one_bg: "#24283b",
            one_bg2: "#414868",
            grey: "#40486a",
            grey_fg2: "#4f5779",
            light_grey: "#545c7e",
            red: "#f7768e",
            green: "#9ece6a",
            nord_blue: "#80a8fd",
            blue: "#7aa2f7",
            yellow: "#e0af68",
            orange: "#ff9e64",
            line: "#32333e",
            lightbg: "#32333e",
        },
        base16: [
            "#1a1b26", "#16161e", "#2f3549", "#444b6a", "#787c99", "#a9b1d6", "#cbccd1", "#d5d6db",
            "#73daca", "#ff9e64", "#0db9d7", "#9ece6a", "#b4f9f8", "#2ac3de", "#bb9af7", "#f7768e",
        ],
    },
    ThemeDefinition {
        name: "Night Owl",
        base30: Base30 {
            darker_black: "#010f20",
            black: "#011627",
            black2: "#091e2f",
            one_bg: "#112637",
            one_bg2: "#1b3041",
            grey: "#2c4152",
            grey_fg2: "#3c5162",
            light_grey: "#495e6f",
            red: "#f78c6c",
            green: "#29E68E",
            nord_blue: "#78a0f5",
            blue: "#82aaff",
            yellow: "#ffcb8b",
            orange: "#FFAD60",
            line: "#182d3e",
            lightbg: "#1a2f40",
        },
        base16: [
            "#011627", "#0c2132", "#172c3d", "#223748", "#2c4152", "#ced6e3", "#d6deeb", "#feffff",
            "#ecc48d", "#f78c6c", "#c792ea", "#29E68E", "#aad2ff", "#82aaff", "#c792ea", "#f78c6c",
        ],
    },
    ThemeDefinition {
        name: "Rosé Pine",
        base30: Base30 {
            darker_black: "#13111e",
            black: "#191724",
            black2: "#1f1d2a",
            one_bg: "#262431",
            one_bg2: "#2d2b38",
            grey: "#3f3d4a",
            grey_fg2: "#514f5c",
            light_grey: "#5d5b68",
            red: "#eb6f92",
            green: "#ABE9B3",
            nord_blue: "#86b9c2",
            blue: "#8bbec7",
            yellow: "#f6c177",
            orange: "#f6c177",
            line: "#2e2c39",
            lightbg: "#2d2b38",
        },
        base16: [
            "#191724", "#1f1d2e", "#26233a", "#6e6a86", "#908caa", "#e0def4", "#e0def4", "#524f67",
            "#eb6f92", "#f6c177", "#ebbcba", "#31748f", "#9ccfd8", "#c4a7e7", "#f6c177", "#524f67",
        ],
    },
    ThemeDefinition {
        name: "Oxocarbon",
        base30: Base30 {
            darker_black: "#0f0f0f",
            black: "#161616",
            black2: "#202020",
            one_bg: "#2a2a2a",
            one_bg2: "#343434",
            grey: "#464646",
            grey_fg2: "#555555",
            light_grey: "#5f5f5f",
            red: "#ee5396",
            green: "#42be65",
            nord_blue: "#78a9ff",
            blue: "#33b1ff",
            yellow: "#FAE3B0",
            orange: "#F8BD96",
            line: "#383747",
            lightbg: "#2a2a2a",
        },
        base16: [
            "#161616", "#262626", "#393939", "#525252", "#dde1e6", "#f2f4f8", "#ffffff", "#08bdba",
            "#3ddbd9", "#78a9ff", "#ee5396", "#33b1ff", "#ff7eb6", "#42be65", "#be95ff", "#82cfff",
        ],
    },
    ThemeDefinition {
        name: "Nord",
        base30: Base30 {
            darker_black: "#2a303c",
            black: "#2E3440",
            black2: "#343a46",
            one_bg: "#373d49",
            one_bg2: "#464c58",
            grey: "#4b515d",
            grey_fg2: "#606672",
            light_grey: "#646a76",
            red: "#BF616A",
            green: "#A3BE8C",
            nord_blue: "#81A1C1",
            blue: "#7797b7",
            yellow: "#EBCB8B",
            orange: "#e39a83",
            line: "#414753",
            lightbg: "#3f4551",
        },
        base16: [
            "#2E3440", "#3B4252", "#434C5E", "#4C566A", "#D8DEE9", "#E5E9F0", "#ECEFF4", "#8FBCBB",
            "#88C0D0", "#81A1C1", "#88C0D0", "#A3BE8C", "#81A1C1", "#81A1C1", "#81A1C1", "#B48EAD",
        ],
    },
    ThemeDefinition {
        name: "Poimandres",
        base30: Base30 {
            darker_black: "#171922",
            black: "#1b1e28",
            black2: "#222633",
            one_bg: "#2b3040",
            one_bg2: "#32384a",
            grey: "#48506a",
            grey_fg2: "#5d678a",
            light_grey: "#657096",
            red: "#D0679D",
            green: "#5FB3A1",
            nord_blue: "#91B4D5",
            blue: "#89DDFF",
            yellow: "#FFFAC2",
            orange: "#91B4D5",
            line: "#303340",
            lightbg: "#32384a",
        },
        base16: [
            "#1b1e28", "#2b3040", "#32384a", "#3b4258", "#48506a", "#A6ACCD", "#b6d7f4", "#ffffff",
            "#A6ACCD", "#D0679D", "#5DE4C7", "#5DE4C7", "#89DDFF", "#ADD7FF", "#91B4D5", "#ffffff",
        ],
    },
    ThemeDefinition {
        name: "Everblush",
        base30: Base30 {
            darker_black: "#10171a",
            black: "#141b1e",
            black2: "#1a2124",
            one_bg: "#1e2528",
            one_bg2: "#272e31",
            grey: "#3c4346",
            grey_fg2: "#50575a",
            light_grey: "#50575a",
            red: "#e57474",
            green: "#8ccf7e",
            nord_blue: "#5aa3db",
            blue: "#67b0e8",
            yellow: "#e5c76b",
            orange: "#fcb163",
            line: "#22292b",
            lightbg: "#262d30",
        },
        base16: [
            "#141b1e", "#1e2528", "#282f32", "#2d3437", "#3c4346", "#dadada", "#e4e4e4", "#dadada",
            "#e57474", "#fcb163", "#e5c76b", "#8ccf7e", "#6cbfbf", "#67b0e8", "#c47fd5", "#ef7d7d",
        ],
    },
    ThemeDefinition {
        name: "DoomChad",
        base30: Base30 {
            darker_black: "#22262e",
            black: "#282c34",
            black2: "#2e323a",
            one_bg: "#32363e",
            one_bg2: "#3c4048",
            grey: "#494d55",
            grey_fg2: "#5d6169",
            light_grey: "#676b73",
            red: "#ff6b5a",
            green: "#98be65",
            nord_blue: "#47a5e5",
            blue: "#51afef",
            yellow: "#ECBE7B",
            orange: "#ea9558",
            line: "#3b3f47",
            lightbg: "#3a3e46",
        },
        base16: [
            "#282c34", "#32363e", "#3c4048", "#4e525a", "#5a5e66", "#a7aebb", "#b3bac7", "#bbc2cf",
            "#ff6c6b", "#ea9558", "#ECBE7B", "#98be65", "#66c4ff", "#dc8ef3", "#48a6e6", "#c85a50",
        ],
    },
    ThemeDefinition {
        name: "Gatekeeper",
        base30: Base30 {
            darker_black: "#0a0a0a",
            black: "#101010",
            black2: "#181818",
            one_bg: "#1e1e1e",
            one_bg2: "#252525",
            grey: "#363636",
            grey_fg2: "#454545",
            light_grey: "#4d4d4d",
            red: "#ff1a67",
            green: "#00e756",
            nord_blue: "#5c6ab2",
            blue: "#29adff",
            yellow: "#fff024",
            orange: "#ffa300",
            line: "#2c2c2c",
            lightbg: "#272727",
        },
        base16: [
            "#101010", "#171717", "#1e1e1e", "#252525", "#2c2c2c", "#d8d9dd", "#d2d3d7", "#cccdd1",
            "#ffb20f", "#ff004d", "#be620a", "#00e756", "#29adff", "#c54bcf", "#ff4394", "#ffccaa",
        ],
    },
    ThemeDefinition {
        name: "Yoru",
        base30: Base30 {
            darker_black: "#060809",
            black: "#0c0e0f",
            black2: "#141617",
            one_bg: "#161819",
            one_bg2: "#1f2122",
            grey: "#343637",
            grey_fg2: "#484a4b",
            light_grey: "#505253",
            red: "#DF5B61",
            green: "#78B892",
            nord_blue: "#5A84BC",
            blue: "#6791C9",
            yellow: "#ecd28b",
            orange: "#E89982",
            line: "#1b1d1e",
            lightbg: "#1d1f20",
        },
        base16: [
            "#0c0e0f", "#121415", "#242626", "#1f2122", "#27292a", "#edeff0", "#e4e6e7", "#f2f4f5",
            "#f26e74", "#ecd28b", "#e79881", "#82c29c", "#6791C9", "#709ad2", "#c58cec", "#e8646a",
        ],
    },
    ThemeDefinition {
        name: "Decay",
        base30: Base30 {
            darker_black: "#111519",
            black: "#171B20",
            black2: "#1e2227",
            one_bg: "#262a2f",
            one_bg2: "#2f3338",
            grey: "#41454a",
            grey_fg2: "#505459",
            light_grey: "#5a5e63",
            red: "#e26c7c",
            green: "#78DBA9",
            nord_blue: "#96b5ee",
            blue: "#86aaec",
            yellow: "#ecd3a0",
            orange: "#e9a180",
            line: "#282d35",
            lightbg: "#2b3038",
        },
        base16: [
            "#171B20", "#21262e", "#242931", "#485263", "#485263", "#b6beca", "#dee1e6", "#dee1e6",
            "#70A5EB", "#e9a180", "#f1cf8a", "#78DBA9", "#e26c7c", "#86aaec", "#c68aee", "#9cd1ff",
        ],
    },
    ThemeDefinition {
        name: "Melange",
        base30: Base30 {
            darker_black: "#241f1a",
            black: "#2A2520",
            black2: "#342f2a",
            one_bg: "#39342f",
            one_bg2: "#433e39",
            grey: "#57524d",
            grey_fg2: "#6b6661",
            light_grey: "#75706b",
            red: "#B65C60",
            green: "#86A3A3",
            nord_blue: "#88B3B2",
            blue: "#9AACCE",
            yellow: "#e3b865",
            orange: "#E49B5D",
            line: "#39342f",
            lightbg: "#433e39",
        },
        base16: [
            "#2A2520", "#39342f", "#433e39", "#4d4843", "#57524d", "#ECE1D7", "#e3d8ce", "#d8cdc3",
            "#ECE1D7", "#86A3A3", "#99D59D", "#9AACCE", "#EBC06D", "#EBC06D", "#E49B5D", "#8E733F",
        ],
    },
    ThemeDefinition {
        name: "Ayu Dark",
        base30: Base30 {
            darker_black: "#05080e",
            black: "#0B0E14",
            black2: "#14171d",
            one_bg: "#1c1f25",
            one_bg2: "#24272d",
            grey: "#33363c",
            grey_fg2: "#46494f",
            light_grey: "#54575d",
            red: "#F07178",
            green: "#AAD84C",
            nord_blue: "#43b0e6",
            blue: "#36A3D9",
            yellow: "#E7C547",
            orange: "#ffa455",
            line: "#24272d",
            lightbg: "#24272d",
        },
        base16: [
            "#0B0E14", "#1c1f25", "#24272d", "#2b2e34", "#33363c", "#c9c7be", "#E6E1CF", "#D9D7CE",
            "#c9c7be", "#FFEE99", "#56c3f9", "#AAD84C", "#FFB454", "#F07174", "#FFB454", "#CBA6F7",
        ],
    },
];

fn build(definition: &ThemeDefinition) -> ThemeTokens {
    let b30 = &definition.base30;
    let b16 = &definition.base16;
    let mut theme = ThemeTokens::neema_black();

    theme.surfaces = SurfaceTokens {
        bg: b30.black.into(),
        bg_elevated: b30.black2.into(),
        bg_overlay: b30.one_bg.into(),
        bg_hover: b30.one_bg.into(),
        bg_active: b30.one_bg2.into(),
        bg_input: b30.darker_black.into(),
    };
    theme.borders = BorderTokens {
        border: b30.line.into(),
        border_strong: b30.grey.into(),
        focus_ring: b30.blue.into(),
    };
    theme.text = TextTokens {
        text: b16[5].into(),
        text_muted: b30.light_grey.into(),
        text_disabled: b30.grey_fg2.into(),
        text_inverse: b30.black.into(),
    };
    theme.accent = AccentTokens {
        accent: b30.blue.into(),
        accent_hover: b30.nord_blue.into(),
        accent_soft: b30.lightbg.into(),
    };
    theme.semantic = SemanticTokens {
        success: b30.green.into(),
        warning: b30.yellow.into(),
        error: b30.red.into(),
        info: b30.blue.into(),
        dirty: b30.red.into(),
        modified: b30.orange.into(),
    };

    theme.terminal.term_bg = b30.black.into();
    theme.terminal.term_fg = b16[5].into();
    theme.terminal.term_cursor = b30.blue.into();
    theme.terminal.term_selection = b16[2].into();
    // NvChad base46/lua/base46/term.lua, in terminal_color_0 through 15 order.
    theme.terminal.ansi = AnsiPalette {
        black: b16[1].into(),
        red: b16[8].into(),
        green: b16[11].into(),
        yellow: b16[10].into(),
        blue: b16[13].into(),
        magenta: b16[14].into(),
        cyan: b16[12].into(),
        white: b16[5].into(),
        bright_black: b16[3].into(),
        bright_red: b16[8].into(),
        bright_green: b16[11].into(),
        bright_yellow: b16[10].into(),
        bright_blue: b16[13].into(),
        bright_magenta: b16[14].into(),
        bright_cyan: b16[12].into(),
        bright_white: b16[7].into(),
    };
    theme.syntax = SyntaxTokens {
        keyword: b16[14].into(),
        string: b16[11].into(),
        number: b16[9].into(),
        comment: b16[3].into(),
        function: b16[13].into(),
        ty: b16[10].into(),
        operator: b16[5].into(),
        punctuation: b16[15].into(),
    };
    theme
}

/// Resolve a curated NvChad theme by its display name.
pub fn builtin(name: &str) -> Option<ThemeTokens> {
    THEMES
        .iter()
        .find(|definition| definition.name == name)
        .map(build)
}

/// Whether a display name belongs to the curated NvChad collection.
pub fn contains(name: &str) -> bool {
    THEMES.iter().any(|definition| definition.name == name)
}

/// Curated NvChad display names, in gallery order.
pub fn names() -> Vec<&'static str> {
    THEMES.iter().map(|definition| definition.name).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_builtin_resolves_to_valid_tokens_and_a_collection() {
        let all_names = ThemeTokens::builtin_names();
        assert_eq!(all_names.len(), 39);
        assert_eq!(all_names.iter().copied().collect::<BTreeSet<_>>().len(), 39);
        assert_eq!(&all_names[..18], names().as_slice());
        assert_eq!(ThemeTokens::collection("Neema Black"), "Neema");
        assert_eq!(ThemeTokens::collection("Dark Modern"), "VS Code");

        for name in all_names {
            let theme = ThemeTokens::builtin(name)
                .unwrap_or_else(|| panic!("built-in theme {name} did not resolve"));
            theme
                .validate()
                .unwrap_or_else(|error| panic!("built-in theme {name} is invalid: {error}"));
            assert!(matches!(
                ThemeTokens::collection(name),
                "NvChad" | "Neema" | "VS Code"
            ));
        }
    }

    #[test]
    fn nvchad_terminals_use_the_base46_ansi_palette() {
        let vscode_ansi = ThemeTokens::neema_black().terminal.ansi;

        for definition in THEMES {
            let theme = builtin(definition.name).expect("NvChad theme");
            let ansi = &theme.terminal.ansi;
            let b16 = &definition.base16;
            let expected = [
                b16[1], b16[8], b16[11], b16[10], b16[13], b16[14], b16[12], b16[5], b16[3],
                b16[8], b16[11], b16[10], b16[13], b16[14], b16[12], b16[7],
            ];
            let actual = ansi
                .entries()
                .into_iter()
                .map(|(_, color)| color)
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "ANSI mismatch for {}", definition.name);
            assert_ne!(
                *ansi, vscode_ansi,
                "{} retained the VS Code ANSI palette",
                definition.name
            );
            assert_eq!(ThemeTokens::collection(definition.name), "NvChad");
        }
    }
}
