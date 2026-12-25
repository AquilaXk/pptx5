use crate::{
    ArrowEndKind, BorderMask, BorderSet, DashPreset, Emu, FillStyle, RgbColor, StrokeStyle,
    TablePartStyle, TableRegion, TableStyleDef, ThemePalette,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinTableFamily {
    NoStyleNoGrid,
    TableGrid,
    ThemedStyle1,
    ThemedStyle2,
    LightStyle1,
    LightStyle2,
    LightStyle3,
    MediumStyle1,
    MediumStyle2,
    MediumStyle3,
    MediumStyle4,
    DarkStyle1,
    DarkStyle2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PredefinedTableStyleMeta {
    pub guid: &'static str,
    pub display_name: &'static str,
    pub family: BuiltinTableFamily,
    pub primary_slot: Option<&'static str>,
    pub secondary_slot: Option<&'static str>,
}

pub const BUILTIN_OFFICE_TABLE_STYLES: &[PredefinedTableStyleMeta] = &[
    PredefinedTableStyleMeta {
        guid: "{2D5ABB26-0587-4C30-8999-92F81FD0307C}",
        display_name: "No Style, No Grid",
        family: BuiltinTableFamily::NoStyleNoGrid,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{3C2FFA5D-87B4-456A-9821-1D502468CF0F}",
        display_name: "Themed Style 1 - Accent 1",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{284E427A-3D55-4303-BF80-6455036E1DE7}",
        display_name: "Themed Style 1 - Accent 2",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{69C7853C-536D-4A76-A0AE-DD22124D55A5}",
        display_name: "Themed Style 1 - Accent 3",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{775DCB02-9BB8-47FD-8907-85C794F793BA}",
        display_name: "Themed Style 1 - Accent 4",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{35758FB7-9AC5-4552-8A53-C91805E547FA}",
        display_name: "Themed Style 1 - Accent 5",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{08FB837D-C827-4EFA-A057-4D05807E0F7C}",
        display_name: "Themed Style 1 - Accent 6",
        family: BuiltinTableFamily::ThemedStyle1,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5940675A-B579-460E-94D1-54222C63F5DA}",
        display_name: "No Style, Table Grid",
        family: BuiltinTableFamily::TableGrid,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{D113A9D2-9D6B-4929-AA2D-F23B5EE8CBE7}",
        display_name: "Themed Style 2 - Accent 1",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{18603FDC-E32A-4AB5-989C-0864C3EAD2B8}",
        display_name: "Themed Style 2 - Accent 2",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{306799F8-075E-4A3A-A7F6-7FBC6576F1A4}",
        display_name: "Themed Style 2 - Accent 3",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{E269D01E-BC32-4049-B463-5C60D7B0CCD2}",
        display_name: "Themed Style 2 - Accent 4",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{327F97BB-C833-4FB7-BDE5-3F7075034690}",
        display_name: "Themed Style 2 - Accent 5",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{638B1855-1B75-4FBE-930C-398BA8C253C6}",
        display_name: "Themed Style 2 - Accent 6",
        family: BuiltinTableFamily::ThemedStyle2,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{9D7B26C5-4107-4FEC-AEDC-1716B250A1EF}",
        display_name: "Light Style 1",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{3B4B98B0-60AC-42C2-AFA5-B58CD77FA1E5}",
        display_name: "Light Style 1 - Accent 1",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{0E3FDE45-AF77-4B5C-9715-49D594BDF05E}",
        display_name: "Light Style 1 - Accent 2",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{C083E6E3-FA7D-4D7B-A595-EF9225AFEA82}",
        display_name: "Light Style 1 - Accent 3",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{D27102A9-8310-4765-A935-A1911B00CA55}",
        display_name: "Light Style 1 - Accent 4",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5FD0F851-EC5A-4D38-B0AD-8093EC10F338}",
        display_name: "Light Style 1 - Accent 5",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{68D230F3-CF80-4859-8CE7-A43EE81993B5}",
        display_name: "Light Style 1 - Accent 6",
        family: BuiltinTableFamily::LightStyle1,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{7E9639D4-E3E2-4D34-9284-5A2195B3D0D7}",
        display_name: "Light Style 2",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{69012ECD-51FC-41F1-AA8D-1B2483CD663E}",
        display_name: "Light Style 2 - Accent 1",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{72833802-FEF1-4C79-8D5D-14CF1EAF98D9}",
        display_name: "Light Style 2 - Accent 2",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{F2DE63D5-997A-4646-A377-4702673A728D}",
        display_name: "Light Style 2 - Accent 3",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{17292A2E-F333-43FB-9621-5CBBE7FDCDCB}",
        display_name: "Light Style 2 - Accent 4",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5A111915-BE36-4E01-A7E5-04B1672EAD32}",
        display_name: "Light Style 2 - Accent 5",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{912C8C85-51F0-491E-9774-3900AFEF0FD7}",
        display_name: "Light Style 2 - Accent 6",
        family: BuiltinTableFamily::LightStyle2,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{616DA210-FB5B-4158-B5E0-FEB733F419BA}",
        display_name: "Light Style 3",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{BC89EF96-8CEA-46FF-86C4-4CE0E7609802}",
        display_name: "Light Style 3 - Accent 1",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5DA37D80-6434-44D0-A028-1B22A696006F}",
        display_name: "Light Style 3 - Accent 2",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{8799B23B-EC83-4686-B30A-512413B5E67A}",
        display_name: "Light Style 3 - Accent 3",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{ED083AE6-46FA-4A59-8FB0-9F97EB10719F}",
        display_name: "Light Style 3 - Accent 4",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{BDBED569-4797-4DF1-A0F4-6AAB3CD982D8}",
        display_name: "Light Style 3 - Accent 5",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{E8B1032C-EA38-4F05-BA0D-38AFFFC7BED3}",
        display_name: "Light Style 3 - Accent 6",
        family: BuiltinTableFamily::LightStyle3,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{793D81CF-94F2-401A-BA57-92F5A7B2D0C5}",
        display_name: "Medium Style 1",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{B301B821-A1FF-4177-AEE7-76D212191A09}",
        display_name: "Medium Style 1 - Accent 1",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{9DCAF9ED-07DC-4A11-8D7F-57B35C25682E}",
        display_name: "Medium Style 1 - Accent 2",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{1FECB4D8-DB02-4DC6-A0A2-4F2EBAE1DC90}",
        display_name: "Medium Style 1 - Accent 3",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{1E171933-4619-4E11-9A3F-F7608DF75F80}",
        display_name: "Medium Style 1 - Accent 4",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{FABFCF23-3B69-468F-B69F-88F6DE6A72F2}",
        display_name: "Medium Style 1 - Accent 5",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{10A1B5D5-9B99-4C35-A422-299274C87663}",
        display_name: "Medium Style 1 - Accent 6",
        family: BuiltinTableFamily::MediumStyle1,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{073A0DAA-6AF3-43AB-8588-CEC1D06C72B9}",
        display_name: "Medium Style 2",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}",
        display_name: "Medium Style 2 - Accent 1",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{21E4AEA4-8DFA-4A89-87EB-49C32662AFE0}",
        display_name: "Medium Style 2 - Accent 2",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{F5AB1C69-6EDB-4FF4-983F-18BD219EF322}",
        display_name: "Medium Style 2 - Accent 3",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{00A15C55-8517-42AA-B614-E9B94910E393}",
        display_name: "Medium Style 2 - Accent 4",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{7DF18680-E054-41AD-8BC1-D1AEF772440D}",
        display_name: "Medium Style 2 - Accent 5",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{93296810-A885-4BE3-A3E7-6D5BEEA58F35}",
        display_name: "Medium Style 2 - Accent 6",
        family: BuiltinTableFamily::MediumStyle2,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{8EC20E35-A176-4012-BC5E-935CFFF8708E}",
        display_name: "Medium Style 3",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{6E25E649-3F16-4E02-A733-19D2CDBF48F0}",
        display_name: "Medium Style 3 - Accent 1",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{85BE263C-DBD7-4A20-BB59-AAB30ACAA65A}",
        display_name: "Medium Style 3 - Accent 2",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{EB344D84-9AFB-497E-A393-DC336BA19D2E}",
        display_name: "Medium Style 3 - Accent 3",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{EB9631B5-78F2-41C9-869B-9F39066F8104}",
        display_name: "Medium Style 3 - Accent 4",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{74C1A8A3-306A-4EB7-A6B1-4F7E0EB9C5D6}",
        display_name: "Medium Style 3 - Accent 5",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{2A488322-F2BA-4B5B-9748-0D474271808F}",
        display_name: "Medium Style 3 - Accent 6",
        family: BuiltinTableFamily::MediumStyle3,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{D7AC3CCA-C797-4891-BE02-D94E43425B78}",
        display_name: "Medium Style 4",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{69CF1AB2-1976-4502-BF36-3FF5EA218861}",
        display_name: "Medium Style 4 - Accent 1",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{8A107856-5554-42FB-B03E-39F5DBC370BA}",
        display_name: "Medium Style 4 - Accent 2",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{0505E3EF-67EA-436B-97B2-0124C06EBD24}",
        display_name: "Medium Style 4 - Accent 3",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{C4B1156A-380E-4F78-BDF5-A606A8083BF9}",
        display_name: "Medium Style 4 - Accent 4",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{22838BEF-8BB2-4498-84A7-C5851F593DF1}",
        display_name: "Medium Style 4 - Accent 5",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{16D9F66E-5EB9-4882-86FB-DCBF35E3C3E4}",
        display_name: "Medium Style 4 - Accent 6",
        family: BuiltinTableFamily::MediumStyle4,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{E8034E78-7F5D-4C2E-B375-FC64B27BC917}",
        display_name: "Dark Style 1",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: None,
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{125E5076-3810-47DD-B79F-674D7AD40C01}",
        display_name: "Dark Style 1 - Accent 1",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent1"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{37CE84F3-28C3-443E-9E96-99CF82512B78}",
        display_name: "Dark Style 1 - Accent 2",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent2"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{D03447BB-5D67-496B-8E87-E561075AD55C}",
        display_name: "Dark Style 1 - Accent 3",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent3"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{E929F9F4-4A8F-4326-A1B4-22849713DDAB}",
        display_name: "Dark Style 1 - Accent 4",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent4"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{8FD4443E-F989-4FC4-A0C8-D5A2AF1F390B}",
        display_name: "Dark Style 1 - Accent 5",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent5"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{AF606853-7671-496A-8E4F-DF71F8EC918B}",
        display_name: "Dark Style 1 - Accent 6",
        family: BuiltinTableFamily::DarkStyle1,
        primary_slot: Some("accent6"),
        secondary_slot: None,
    },
    PredefinedTableStyleMeta {
        guid: "{5202B0CA-FC54-4496-8BCA-5EF66A818D29}",
        display_name: "Dark Style 2",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: None,
        secondary_slot: Some("dk2"),
    },
    PredefinedTableStyleMeta {
        guid: "{0660B408-B3CF-4A94-85FC-2B1E0A45F4A2}",
        display_name: "Dark Style 2 - Accent 1, Accent 2",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent1"),
        secondary_slot: Some("accent2"),
    },
    PredefinedTableStyleMeta {
        guid: "{91EBBBCC-DAD2-459C-BE2E-F6DE35CF9A28}",
        display_name: "Dark Style 2 - Accent 3, Accent 4",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent3"),
        secondary_slot: Some("accent4"),
    },
    PredefinedTableStyleMeta {
        guid: "{46F890A9-2807-4EBB-B81D-B2AA78EC7F39}",
        display_name: "Dark Style 2 - Accent 5, Accent 6",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent5"),
        secondary_slot: Some("accent6"),
    },
    PredefinedTableStyleMeta {
        guid: "{2CE12983-1FD9-4845-8F8B-A9A23D252328}",
        display_name: "Dark Style 2 Legacy Alias",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: None,
        secondary_slot: Some("dk2"),
    },
    PredefinedTableStyleMeta {
        guid: "{07C6F6E8-BBA6-4B4C-B0C8-7CFBA7B57A0E}",
        display_name: "Dark Style 2 - Accent 1, Accent 2 Alias",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent1"),
        secondary_slot: Some("accent2"),
    },
    PredefinedTableStyleMeta {
        guid: "{5202B0CA-FC54-4496-8BCA-5EF66A818D2A}",
        display_name: "Dark Style 2 - Accent 3, Accent 4 Alias",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent3"),
        secondary_slot: Some("accent4"),
    },
    PredefinedTableStyleMeta {
        guid: "{C09106E3-ECE3-4323-BA63-F6D34C6C0F7A}",
        display_name: "Dark Style 2 - Accent 5, Accent 6 Alias",
        family: BuiltinTableFamily::DarkStyle2,
        primary_slot: Some("accent5"),
        secondary_slot: Some("accent6"),
    },
];

pub fn builtin_table_style_registry() -> &'static [PredefinedTableStyleMeta] {
    BUILTIN_OFFICE_TABLE_STYLES
}

pub fn lookup_builtin_table_style_meta(guid: &str) -> Option<&'static PredefinedTableStyleMeta> {
    let norm = guid.trim();
    BUILTIN_OFFICE_TABLE_STYLES
        .iter()
        .find(|m| m.guid.eq_ignore_ascii_case(norm) || m.display_name.eq_ignore_ascii_case(norm))
}

#[inline]
fn stroke_solid(color: RgbColor, width_emu: i64) -> StrokeStyle {
    StrokeStyle {
        color,
        alpha: 255,
        width: Emu(width_emu),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    }
}

fn set_all_six_borders(borders: &mut BorderSet, stroke: Option<StrokeStyle>) {
    for bit in [
        BorderMask::LEFT,
        BorderMask::RIGHT,
        BorderMask::TOP,
        BorderMask::BOTTOM,
        BorderMask::INSIDE_H,
        BorderMask::INSIDE_V,
    ] {
        borders.set_slot(bit, stroke);
    }
}

fn set_outer_four_borders(borders: &mut BorderSet, stroke: Option<StrokeStyle>) {
    for bit in [
        BorderMask::LEFT,
        BorderMask::RIGHT,
        BorderMask::TOP,
        BorderMask::BOTTOM,
    ] {
        borders.set_slot(bit, stroke);
    }
}

pub fn synthesize_predefined_table_style(
    guid: &str,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> TableStyleDef {
    let norm = guid.trim().to_ascii_uppercase();
    let dk1 = theme
        .resolve_slot("dk1", color_map)
        .unwrap_or(RgbColor::BLACK);
    let lt1 = theme
        .resolve_slot("lt1", color_map)
        .unwrap_or(RgbColor::WHITE);
    let dk2 = theme.resolve_slot("dk2", color_map).unwrap_or(RgbColor {
        r: 31,
        g: 73,
        b: 125,
    });

    let meta = lookup_builtin_table_style_meta(&norm);
    let family = meta
        .map(|m| m.family)
        .unwrap_or(BuiltinTableFamily::MediumStyle2);
    let primary_base = meta
        .and_then(|m| m.primary_slot)
        .and_then(|slot| theme.resolve_slot(slot, color_map));
    let secondary_base = meta
        .and_then(|m| m.secondary_slot)
        .and_then(|slot| theme.resolve_slot(slot, color_map));

    let mut def = TableStyleDef {
        style_id: norm,
        table_bg: None,
        parts: Default::default(),
    };

    match family {
        BuiltinTableFamily::NoStyleNoGrid => {
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);
        }
        BuiltinTableFamily::TableGrid => {
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, Some(stroke_solid(dk1, 12_700)));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);
        }
        BuiltinTableFamily::ThemedStyle1 => {
            let acc = primary_base.unwrap_or(dk2);
            let grid_clr = acc.apply_tint(50_000);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, Some(stroke_solid(grid_clr, 12_700)));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(lt1, 25_400)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::ThemedStyle2 => {
            let acc = primary_base.unwrap_or(dk2);
            def.table_bg = Some(FillStyle::solid_opaque(acc.apply_tint(20_000)));

            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            whole
                .borders
                .set_slot(BorderMask::INSIDE_H, Some(stroke_solid(lt1, 12_700)));
            whole
                .borders
                .set_slot(BorderMask::INSIDE_V, Some(stroke_solid(lt1, 12_700)));
            set_outer_four_borders(&mut whole.borders, Some(stroke_solid(lt1, 12_700)));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(lt1.apply_shade(90_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let lrow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_shade(75_000))),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::LightStyle1 => {
            let acc = primary_base.unwrap_or(dk1);
            let bdr = stroke_solid(acc, 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            whole.borders.set_slot(BorderMask::TOP, Some(bdr));
            whole.borders.set_slot(BorderMask::BOTTOM, Some(bdr));
            whole.borders.set_slot(BorderMask::LEFT, None);
            whole.borders.set_slot(BorderMask::RIGHT, None);
            whole.borders.set_slot(BorderMask::INSIDE_H, None);
            whole.borders.set_slot(BorderMask::INSIDE_V, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let band_clr = if primary_base.is_some() {
                acc.apply_lum_transform(Some(20_000), Some(80_000))
            } else {
                dk1.apply_tint(12_000)
            };
            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(band_clr)),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(band_clr)),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders.set_slot(BorderMask::BOTTOM, Some(bdr));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                text_color: Some(acc),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                text_color: Some(acc),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                text_color: Some(acc),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::LightStyle2 => {
            let acc = primary_base.unwrap_or(dk1);
            let bdr = stroke_solid(acc, 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_outer_four_borders(&mut whole.borders, Some(bdr));
            whole.borders.set_slot(BorderMask::INSIDE_H, None);
            whole.borders.set_slot(BorderMask::INSIDE_V, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let mut b1h = TablePartStyle::default();
            b1h.borders.set_slot(BorderMask::TOP, Some(bdr));
            b1h.borders.set_slot(BorderMask::BOTTOM, Some(bdr));
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::LightStyle3 => {
            let acc = primary_base.unwrap_or(dk1);
            let bdr = stroke_solid(acc.apply_tint(50_000), 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, Some(bdr));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let band_clr = acc.apply_tint(20_000);
            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(band_clr)),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(band_clr)),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::None),
                text_color: Some(acc),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::MediumStyle1 => {
            let acc = primary_base.unwrap_or(dk1);
            let bdr = stroke_solid(acc.apply_tint(60_000), 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(lt1)),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_outer_four_borders(&mut whole.borders, Some(bdr));
            whole.borders.set_slot(BorderMask::INSIDE_H, Some(bdr));
            whole.borders.set_slot(BorderMask::INSIDE_V, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::MediumStyle2 => {
            let acc = primary_base.unwrap_or_else(|| {
                theme
                    .resolve_slot("accent1", color_map)
                    .unwrap_or(RgbColor {
                        r: 68,
                        g: 114,
                        b: 196,
                    })
            });
            let w_st = stroke_solid(lt1, 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, Some(w_st));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(lt1, 38_100)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(lt1, 38_100)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::MediumStyle3 => {
            let acc = primary_base.unwrap_or(dk1);
            let st = stroke_solid(dk1, 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(lt1)),
                text_color: Some(dk1),
                ..Default::default()
            };
            whole.borders.set_slot(BorderMask::TOP, Some(st));
            whole.borders.set_slot(BorderMask::BOTTOM, Some(st));
            whole.borders.set_slot(BorderMask::LEFT, None);
            whole.borders.set_slot(BorderMask::RIGHT, None);
            whole.borders.set_slot(BorderMask::INSIDE_H, None);
            whole.borders.set_slot(BorderMask::INSIDE_V, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(dk1.apply_tint(20_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(dk1.apply_tint(20_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(dk1, 25_400)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(dk1, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_shade(75_000))),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::MediumStyle4 => {
            let acc = primary_base.unwrap_or(dk1);
            let bdr = stroke_solid(acc, 12_700);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, Some(bdr));
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(acc.apply_tint(20_000))),
                text_color: Some(acc.apply_shade(55_000)),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(dk1.apply_tint(25_000))),
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(acc, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
        BuiltinTableFamily::DarkStyle1 => {
            let base = primary_base.unwrap_or(dk1);
            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(25_000))),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(45_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(45_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let fcol = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(dk1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(dk1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);

            let mut frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            frow.borders
                .set_slot(BorderMask::BOTTOM, Some(stroke_solid(lt1, 19_050)));
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let nw = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::NwCell as usize] = Some(nw);

            let ne = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::NeCell as usize] = Some(ne);

            let mut lrow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(lt1, 19_050)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let sw = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(dk1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::SwCell as usize] = Some(sw);

            let se = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(base.apply_tint(62_000))),
                text_color: Some(dk1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::SeCell as usize] = Some(se);
        }
        BuiltinTableFamily::DarkStyle2 => {
            let hdr_clr = primary_base.unwrap_or(dk1);
            let body_clr = secondary_base.unwrap_or(dk2);

            let mut whole = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(body_clr.apply_tint(20_000))),
                text_color: Some(dk1),
                ..Default::default()
            };
            set_all_six_borders(&mut whole.borders, None);
            def.parts[TableRegion::WholeTbl as usize] = Some(whole);

            let b1h = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(body_clr.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1H as usize] = Some(b1h);

            let b1v = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(body_clr.apply_tint(40_000))),
                ..Default::default()
            };
            def.parts[TableRegion::Band1V as usize] = Some(b1v);

            let frow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(hdr_clr)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstRow as usize] = Some(frow);

            let mut lrow = TablePartStyle {
                fill: Some(FillStyle::solid_opaque(body_clr)),
                text_color: Some(lt1),
                bold: Some(true),
                ..Default::default()
            };
            lrow.borders
                .set_slot(BorderMask::TOP, Some(stroke_solid(lt1, 25_400)));
            def.parts[TableRegion::LastRow as usize] = Some(lrow);

            let fcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::FirstCol as usize] = Some(fcol);

            let lcol = TablePartStyle {
                bold: Some(true),
                ..Default::default()
            };
            def.parts[TableRegion::LastCol as usize] = Some(lcol);
        }
    }

    def
}

use pptx5_xml::{XmlElement, XmlNode};

fn make_xml_el(name: &str, attrs: Vec<(&str, String)>, children: Vec<XmlElement>) -> XmlElement {
    XmlElement {
        name: name.to_string(),
        attrs: attrs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        children: children.into_iter().map(XmlNode::Element).collect(),
    }
}

fn serialize_srgb_fill_xml(fill: &FillStyle) -> Option<XmlElement> {
    match fill {
        FillStyle::None => Some(make_xml_el(
            "a:fill",
            Vec::new(),
            vec![make_xml_el("a:noFill", Vec::new(), Vec::new())],
        )),
        FillStyle::Solid { color, alpha } => {
            let mut srgb_children = Vec::new();
            if *alpha < 255 {
                let pct = ((*alpha as i64) * 100_000) / 255;
                srgb_children.push(make_xml_el(
                    "a:alpha",
                    vec![("val", pct.to_string())],
                    Vec::new(),
                ));
            }
            let srgb = make_xml_el(
                "a:srgbClr",
                vec![("val", color.to_hex_upper())],
                srgb_children,
            );
            let solid = make_xml_el("a:solidFill", Vec::new(), vec![srgb]);
            Some(make_xml_el("a:fill", Vec::new(), vec![solid]))
        }
        _ => None,
    }
}

fn serialize_border_slot_xml(tag: &str, slot: Option<Option<StrokeStyle>>) -> Option<XmlElement> {
    let inner = slot?;
    let ln = match inner {
        None => make_xml_el(
            "a:ln",
            Vec::new(),
            vec![make_xml_el("a:noFill", Vec::new(), Vec::new())],
        ),
        Some(st) => {
            let srgb = make_xml_el(
                "a:srgbClr",
                vec![("val", st.color.to_hex_upper())],
                Vec::new(),
            );
            let solid = make_xml_el("a:solidFill", Vec::new(), vec![srgb]);
            make_xml_el(
                "a:ln",
                vec![("w", st.width.0.to_string()), ("cmpd", "sng".to_string())],
                vec![solid],
            )
        }
    };
    Some(make_xml_el(tag, Vec::new(), vec![ln]))
}

fn serialize_table_part_xml(tag: &str, part: &TablePartStyle) -> XmlElement {
    let mut children = Vec::new();
    if part.bold.is_some() || part.italic.is_some() || part.text_color.is_some() {
        let mut attrs = Vec::new();
        if let Some(true) = part.bold {
            attrs.push(("b", "on".to_string()));
        }
        if let Some(true) = part.italic {
            attrs.push(("i", "on".to_string()));
        }
        let mut tx_children = vec![make_xml_el(
            "a:fontRef",
            vec![("idx", "minor".to_string())],
            vec![make_xml_el(
                "a:schemeClr",
                vec![("val", "tx1".to_string())],
                Vec::new(),
            )],
        )];
        if let Some(c) = part.text_color {
            tx_children.push(make_xml_el(
                "a:srgbClr",
                vec![("val", c.to_hex_upper())],
                Vec::new(),
            ));
        }
        children.push(make_xml_el("a:tcTxStyle", attrs, tx_children));
    }

    let mut tc_style_children = Vec::new();
    let mut bdr_children = Vec::new();
    for &(slot_tag, bit) in &[
        ("a:left", BorderMask::LEFT),
        ("a:right", BorderMask::RIGHT),
        ("a:top", BorderMask::TOP),
        ("a:bottom", BorderMask::BOTTOM),
        ("a:insideH", BorderMask::INSIDE_H),
        ("a:insideV", BorderMask::INSIDE_V),
        ("a:tl2br", BorderMask::TL_TO_BR),
        ("a:tr2bl", BorderMask::BL_TO_TR),
    ] {
        if let Some(b_el) = serialize_border_slot_xml(slot_tag, part.borders.get_slot(bit)) {
            bdr_children.push(b_el);
        }
    }
    if !bdr_children.is_empty() {
        tc_style_children.push(make_xml_el("a:tcBdr", Vec::new(), bdr_children));
    }
    if let Some(ref f) = part.fill {
        if let Some(f_el) = serialize_srgb_fill_xml(f) {
            tc_style_children.push(f_el);
        }
    }
    if !tc_style_children.is_empty() {
        children.push(make_xml_el("a:tcStyle", Vec::new(), tc_style_children));
    }
    make_xml_el(tag, Vec::new(), children)
}

impl TableStyleDef {
    pub fn to_ooxml_element(&self) -> XmlElement {
        let style_name = lookup_builtin_table_style_meta(&self.style_id)
            .map(|m| m.display_name)
            .unwrap_or("Custom Table Style");
        let mut children = Vec::new();
        if let Some(ref bg) = self.table_bg {
            if let Some(f_el) = serialize_srgb_fill_xml(bg) {
                children.push(make_xml_el("a:tblBg", Vec::new(), vec![f_el]));
            }
        }
        const REGION_TAGS: [(&str, TableRegion); 13] = [
            ("a:wholeTbl", TableRegion::WholeTbl),
            ("a:band1H", TableRegion::Band1H),
            ("a:band2H", TableRegion::Band2H),
            ("a:band1V", TableRegion::Band1V),
            ("a:band2V", TableRegion::Band2V),
            ("a:lastCol", TableRegion::LastCol),
            ("a:firstCol", TableRegion::FirstCol),
            ("a:lastRow", TableRegion::LastRow),
            ("a:firstRow", TableRegion::FirstRow),
            ("a:seCell", TableRegion::SeCell),
            ("a:swCell", TableRegion::SwCell),
            ("a:neCell", TableRegion::NeCell),
            ("a:nwCell", TableRegion::NwCell),
        ];
        for &(tag, reg) in &REGION_TAGS {
            if let Some(ref part) = self.parts[reg as usize] {
                children.push(serialize_table_part_xml(tag, part));
            }
        }
        make_xml_el(
            "a:tblStyle",
            vec![
                ("styleId", self.style_id.clone()),
                ("styleName", style_name.to_string()),
            ],
            children,
        )
    }
}

pub fn serialize_table_styles_part_xml(
    guids: &[&str],
    default_guid: &str,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> XmlElement {
    let mut style_els = Vec::with_capacity(guids.len());
    for &g in guids {
        let def = synthesize_predefined_table_style(g, theme, color_map);
        style_els.push(def.to_ooxml_element());
    }
    make_xml_el(
        "a:tblStyleLst",
        vec![
            (
                "xmlns:a",
                "http://schemas.openxmlformats.org/drawingml/2006/main".to_string(),
            ),
            ("def", default_guid.trim().to_ascii_uppercase()),
        ],
        style_els,
    )
}

pub fn list_builtin_table_styles_by_family(
    family: BuiltinTableFamily,
) -> Vec<&'static PredefinedTableStyleMeta> {
    BUILTIN_OFFICE_TABLE_STYLES
        .iter()
        .filter(|m| m.family == family)
        .collect()
}

pub fn resolve_builtin_table_style_guid_by_name(name: &str) -> Option<&'static str> {
    let trimmed = name.trim();
    BUILTIN_OFFICE_TABLE_STYLES
        .iter()
        .find(|m| m.display_name.eq_ignore_ascii_case(trimmed))
        .map(|m| m.guid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table_smartart::parse_tbl_style_element;

    #[test]
    fn all_78_builtin_office_table_styles_synthesize_and_roundtrip_xml() {
        assert_eq!(BUILTIN_OFFICE_TABLE_STYLES.len(), 78);
        let theme = ThemePalette::default();
        let cmap = BTreeMap::new();
        for meta in BUILTIN_OFFICE_TABLE_STYLES {
            let found = lookup_builtin_table_style_meta(meta.guid).expect("guid lookup");
            assert_eq!(found.display_name, meta.display_name);
            let def = synthesize_predefined_table_style(meta.guid, &theme, &cmap);
            assert!(def.parts[TableRegion::WholeTbl as usize].is_some());
            let xml_el = def.to_ooxml_element();
            assert_eq!(xml_el.local_name(), "tblStyle");
            let reparsed = parse_tbl_style_element(meta.guid, &xml_el, &theme, &cmap);
            assert!(reparsed.parts[TableRegion::WholeTbl as usize].is_some());
        }
    }

    #[test]
    fn preset_colors_190_and_54_patterns_are_sorted_and_complete() {
        use crate::{
            lookup_preset_color, pattern_bitboard_8x8, ALL_54_PRESET_PATTERNS, PRESET_COLOR_TABLE,
        };
        assert!(PRESET_COLOR_TABLE.len() >= 190);
        for w in PRESET_COLOR_TABLE.windows(2) {
            assert!(
                w[0].0 < w[1].0,
                "unsorted preset color: {} >= {}",
                w[0].0,
                w[1].0
            );
        }
        assert_eq!(
            lookup_preset_color("cornflowerBlue"),
            Some(RgbColor {
                r: 100,
                g: 149,
                b: 237
            })
        );
        assert_eq!(ALL_54_PRESET_PATTERNS.len(), 54);
        for &p in &ALL_54_PRESET_PATTERNS {
            assert_ne!(pattern_bitboard_8x8(p), 0);
        }
    }
}
