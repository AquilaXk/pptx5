#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OleObjectKind {
    ExcelWorksheet,
    ExcelChart,
    WordDocument,
    PdfDocument,
    VisioDrawing,
    PackageGeneric,
}

impl OleObjectKind {
    pub fn from_prog_id(prog_id: &str) -> Self {
        let lower = prog_id.to_ascii_lowercase();
        if lower.contains("excel.sheet") || lower.contains("spreadsheet") {
            Self::ExcelWorksheet
        } else if lower.contains("excel.chart") {
            Self::ExcelChart
        } else if lower.contains("word.document") {
            Self::WordDocument
        } else if lower.contains("acroexch") || lower.contains("pdf") {
            Self::PdfDocument
        } else if lower.contains("visio") {
            Self::VisioDrawing
        } else {
            Self::PackageGeneric
        }
    }

    pub fn prog_id(self) -> &'static str {
        match self {
            Self::ExcelWorksheet => "Excel.Sheet.12",
            Self::ExcelChart => "Excel.Chart.8",
            Self::WordDocument => "Word.Document.12",
            Self::PdfDocument => "AcroExch.Document.DC",
            Self::VisioDrawing => "Visio.Drawing.15",
            Self::PackageGeneric => "Package",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::ExcelWorksheet => {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            }
            Self::WordDocument => {
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            }
            Self::ExcelChart
            | Self::PdfDocument
            | Self::VisioDrawing
            | Self::PackageGeneric => "application/vnd.openxmlformats-officedocument.oleObject",
        }
    }

    pub fn relationship_type(self) -> &'static str {
        match self {
            Self::ExcelWorksheet | Self::WordDocument => {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/package"
            }
            Self::ExcelChart
            | Self::PdfDocument
            | Self::VisioDrawing
            | Self::PackageGeneric => {
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject"
            }
        }
    }

    pub fn default_extension(self) -> &'static str {
        match self {
            Self::ExcelWorksheet => "xlsx",
            Self::WordDocument => "docx",
            Self::ExcelChart
            | Self::PdfDocument
            | Self::VisioDrawing
            | Self::PackageGeneric => "bin",
        }
    }

    pub fn badge_accent_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::ExcelWorksheet | Self::ExcelChart => (0x1D, 0x6F, 0x42),
            Self::WordDocument => (0x2B, 0x57, 0x9A),
            Self::PdfDocument => (0xC6, 0x28, 0x28),
            Self::VisioDrawing => (0x39, 0x49, 0xAB),
            Self::PackageGeneric => (0x45, 0x5A, 0x64),
        }
    }

    pub fn short_badge_code(self) -> &'static str {
        match self {
            Self::ExcelWorksheet => "XLS",
            Self::ExcelChart => "CHT",
            Self::WordDocument => "DOC",
            Self::PdfDocument => "PDF",
            Self::VisioDrawing => "VSD",
            Self::PackageGeneric => "BIN",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlePackageSpec {
    pub kind: OleObjectKind,
    pub display_label: String,
    pub source_filename: String,
    pub show_as_icon: bool,
    pub icon_width_px: u32,
    pub icon_height_px: u32,
    pub payload: Vec<u8>,
}

impl OlePackageSpec {
    pub fn new(
        kind: OleObjectKind,
        source_filename: impl Into<String>,
        payload: Vec<u8>,
    ) -> Self {
        let fname = source_filename.into();
        Self {
            kind,
            display_label: fname.clone(),
            source_filename: fname,
            show_as_icon: true,
            icon_width_px: 96,
            icon_height_px: 72,
            payload,
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.display_label = label.into();
        self
    }

    pub fn with_icon_mode(mut self, show_as_icon: bool) -> Self {
        self.show_as_icon = show_as_icon;
        self
    }

    pub fn with_icon_dimensions(mut self, width_px: u32, height_px: u32) -> Self {
        self.icon_width_px = width_px.clamp(32, 512);
        self.icon_height_px = height_px.clamp(32, 512);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedOle10Payload {
    pub label: String,
    pub source_path: String,
    pub command_path: String,
    pub data: Vec<u8>,
}

pub fn wrap_ole10_native_stream(
    label: &str,
    source_filename: &str,
    payload: &[u8],
) -> Vec<u8> {
    let clean_label = sanitize_ansi_filename(label);
    let clean_src = sanitize_ansi_filename(source_filename);
    let mut body = Vec::with_capacity(payload.len() + clean_label.len() + clean_src.len() * 2 + 24);
    body.extend_from_slice(&2u16.to_le_bytes());
    body.extend_from_slice(clean_label.as_bytes());
    body.push(0);
    body.extend_from_slice(clean_src.as_bytes());
    body.push(0);
    body.extend_from_slice(&0u16.to_le_bytes());
    body.extend_from_slice(&3u16.to_le_bytes());
    let cmd_len = (clean_src.len() + 1) as u32;
    body.extend_from_slice(&cmd_len.to_le_bytes());
    body.extend_from_slice(clean_src.as_bytes());
    body.push(0);
    body.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    body.extend_from_slice(payload);
    body.extend_from_slice(&0u16.to_le_bytes());

    let total_body_len = body.len() as u32;
    let mut stream = Vec::with_capacity(4 + body.len());
    stream.extend_from_slice(&total_body_len.to_le_bytes());
    stream.extend_from_slice(&body);
    stream
}

pub fn unwrap_ole10_native_stream(stream: &[u8]) -> Option<DecodedOle10Payload> {
    if stream.len() < 16 {
        return None;
    }
    let declared = u32::from_le_bytes([stream[0], stream[1], stream[2], stream[3]]) as usize;
    let limit = (4 + declared).min(stream.len());
    let mut pos = 4usize;
    if pos + 2 > limit {
        return None;
    }
    let flags1 = u16::from_le_bytes([stream[pos], stream[pos + 1]]);
    pos += 2;
    if flags1 != 2 {
        let raw_data = stream[4..limit].to_vec();
        return Some(DecodedOle10Payload {
            label: String::new(),
            source_path: String::new(),
            command_path: String::new(),
            data: raw_data,
        });
    }
    let (label, next1) = read_nul_string(stream, pos, limit)?;
    let (source_path, next2) = read_nul_string(stream, next1, limit)?;
    pos = next2;
    if pos + 8 > limit {
        return None;
    }
    pos += 4;
    let cmd_len = u32::from_le_bytes([
        stream[pos],
        stream[pos + 1],
        stream[pos + 2],
        stream[pos + 3],
    ]) as usize;
    pos += 4;
    if pos + cmd_len > limit {
        return None;
    }
    let cmd_slice = &stream[pos..pos + cmd_len];
    let cmd_end = cmd_slice
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(cmd_slice.len());
    let command_path = String::from_utf8_lossy(&cmd_slice[..cmd_end]).into_owned();
    pos += cmd_len;
    if pos + 4 > limit {
        return None;
    }
    let data_len = u32::from_le_bytes([
        stream[pos],
        stream[pos + 1],
        stream[pos + 2],
        stream[pos + 3],
    ]) as usize;
    pos += 4;
    if pos + data_len > stream.len() {
        return None;
    }
    let data = stream[pos..pos + data_len].to_vec();
    Some(DecodedOle10Payload {
        label,
        source_path,
        command_path,
        data,
    })
}

fn read_nul_string(buf: &[u8], start: usize, limit: usize) -> Option<(String, usize)> {
    if start >= limit {
        return None;
    }
    let rel_end = buf[start..limit].iter().position(|&b| b == 0)?;
    let s = String::from_utf8_lossy(&buf[start..start + rel_end]).into_owned();
    Some((s, start + rel_end + 1))
}

fn sanitize_ansi_filename(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return "embedded.bin".to_string();
    }
    let mut out = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch.is_ascii() && ch != '\0' {
            out.push(ch);
        } else if ch != '\0' {
            out.push('_');
        }
    }
    if out.is_empty() {
        "embedded.bin".to_string()
    } else {
        out
    }
}

const CFBF_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const SECTOR_SIZE: usize = 512;
const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
const FATSECT: u32 = 0xFFFF_FFFD;
const FREESECT: u32 = 0xFFFF_FFFF;

pub fn build_cfbf_ole10_container(
    label: &str,
    source_filename: &str,
    payload: &[u8],
) -> Vec<u8> {
    let mut native_stream = wrap_ole10_native_stream(label, source_filename, payload);
    if native_stream.len() < 4096 {
        let pad_target = 4096usize;
        native_stream.resize(pad_target, 0);
    }
    let stream_byte_len = native_stream.len() as u64;
    let data_sectors = (native_stream.len() + SECTOR_SIZE - 1) / SECTOR_SIZE;
    let padded_data_len = data_sectors * SECTOR_SIZE;
    let mut data_buf = native_stream;
    data_buf.resize(padded_data_len, 0);

    let mut comp_padded = build_comp_obj_stream("Package");
    comp_padded.resize(4096, 0);
    let comp_sectors = 4096 / SECTOR_SIZE;

    let dir_sector_idx: u32 = 0;
    let comp_first_sector: u32 = 1;
    let native_first_sector: u32 = 1 + (comp_sectors as u32);
    let pre_fat_sectors = 1 + comp_sectors + data_sectors;
    let entries_per_fat = SECTOR_SIZE / 4;
    let mut fat_sectors = (pre_fat_sectors + entries_per_fat - 1) / entries_per_fat;
    while (pre_fat_sectors + fat_sectors + entries_per_fat - 1) / entries_per_fat > fat_sectors {
        fat_sectors += 1;
    }
    let fat_sectors = fat_sectors.min(109);
    let total_sectors = pre_fat_sectors + fat_sectors;

    let mut header = [0u8; SECTOR_SIZE];
    header[0..8].copy_from_slice(&CFBF_MAGIC);
    header[24..26].copy_from_slice(&0x003Eu16.to_le_bytes());
    header[26..28].copy_from_slice(&0x0003u16.to_le_bytes());
    header[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes());
    header[30..32].copy_from_slice(&9u16.to_le_bytes());
    header[32..34].copy_from_slice(&6u16.to_le_bytes());
    header[44..48].copy_from_slice(&(fat_sectors as u32).to_le_bytes());
    header[48..52].copy_from_slice(&dir_sector_idx.to_le_bytes());
    header[56..60].copy_from_slice(&0x0000_1000u32.to_le_bytes());
    header[60..64].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
    header[64..68].copy_from_slice(&0u32.to_le_bytes());
    header[68..72].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
    header[72..76].copy_from_slice(&0u32.to_le_bytes());

    for i in 0..109 {
        let off = 76 + i * 4;
        let val = if i < fat_sectors {
            (pre_fat_sectors + i) as u32
        } else {
            FREESECT
        };
        header[off..off + 4].copy_from_slice(&val.to_le_bytes());
    }

    let mut dir_sector = [0u8; SECTOR_SIZE];
    write_cfbf_dir_entry(
        &mut dir_sector[0..128],
        "Root Entry",
        5,
        1,
        FREESECT,
        FREESECT,
        1,
        ENDOFCHAIN,
        0,
    );
    write_cfbf_dir_entry(
        &mut dir_sector[128..256],
        "\u{0001}Ole10Native",
        2,
        0,
        2,
        FREESECT,
        FREESECT,
        native_first_sector,
        stream_byte_len,
    );
    write_cfbf_dir_entry(
        &mut dir_sector[256..384],
        "\u{0001}CompObj",
        2,
        1,
        FREESECT,
        FREESECT,
        FREESECT,
        comp_first_sector,
        comp_padded.len() as u64,
    );

    let mut fat_entries = vec![FREESECT; fat_sectors * entries_per_fat];
    fat_entries[dir_sector_idx as usize] = ENDOFCHAIN;
    for s in 0..comp_sectors {
        let cur = (comp_first_sector as usize) + s;
        fat_entries[cur] = if s + 1 < comp_sectors {
            (cur + 1) as u32
        } else {
            ENDOFCHAIN
        };
    }
    for s in 0..data_sectors {
        let cur = (native_first_sector as usize) + s;
        fat_entries[cur] = if s + 1 < data_sectors {
            (cur + 1) as u32
        } else {
            ENDOFCHAIN
        };
    }
    for f in 0..fat_sectors {
        let cur = pre_fat_sectors + f;
        if cur < fat_entries.len() {
            fat_entries[cur] = FATSECT;
        }
    }

    let mut out = Vec::with_capacity((1 + total_sectors) * SECTOR_SIZE);
    out.extend_from_slice(&header);
    out.extend_from_slice(&dir_sector);
    out.extend_from_slice(&comp_padded);
    out.extend_from_slice(&data_buf);
    for &entry in &fat_entries {
        out.extend_from_slice(&entry.to_le_bytes());
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn write_cfbf_dir_entry(
    slot: &mut [u8],
    name: &str,
    obj_type: u8,
    color_flag: u8,
    left_id: u32,
    right_id: u32,
    child_id: u32,
    start_sect: u32,
    stream_size: u64,
) {
    let mut utf16: Vec<u16> = name.encode_utf16().collect();
    if utf16.len() > 31 {
        utf16.truncate(31);
    }
    utf16.push(0);
    for (i, &cu) in utf16.iter().enumerate() {
        let off = i * 2;
        slot[off..off + 2].copy_from_slice(&cu.to_le_bytes());
    }
    let name_bytes_len = (utf16.len() * 2) as u16;
    slot[64..66].copy_from_slice(&name_bytes_len.to_le_bytes());
    slot[66] = obj_type;
    slot[67] = color_flag;
    slot[68..72].copy_from_slice(&left_id.to_le_bytes());
    slot[72..76].copy_from_slice(&right_id.to_le_bytes());
    slot[76..80].copy_from_slice(&child_id.to_le_bytes());
    slot[116..120].copy_from_slice(&start_sect.to_le_bytes());
    slot[120..128].copy_from_slice(&stream_size.to_le_bytes());
}

fn build_comp_obj_stream(ansi_prog_id: &str) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&0xFFFE_0001u32.to_le_bytes());
    buf.extend_from_slice(&0x0000_0A03u32.to_le_bytes());
    buf.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    buf.extend_from_slice(&[
        0x0C, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x46,
    ]);
    let s_bytes = ansi_prog_id.as_bytes();
    let len_with_nul = (s_bytes.len() + 1) as u32;
    for _ in 0..3 {
        buf.extend_from_slice(&len_with_nul.to_le_bytes());
        buf.extend_from_slice(s_bytes);
        buf.push(0);
    }
    buf.extend_from_slice(&0x71B2_39F4u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf
}

pub fn extract_cfbf_ole10_payload(cfbf: &[u8]) -> Option<DecodedOle10Payload> {
    if cfbf.len() < SECTOR_SIZE * 2 || cfbf[0..8] != CFBF_MAGIC {
        return None;
    }
    let sector_shift = u16::from_le_bytes([cfbf[30], cfbf[31]]) as usize;
    if !(9..=12).contains(&sector_shift) {
        return None;
    }
    let sec_sz = 1usize << sector_shift;
    if cfbf.len() < sec_sz * 2 {
        return None;
    }
    let first_dir_sect = u32::from_le_bytes([cfbf[48], cfbf[49], cfbf[50], cfbf[51]]);
    let mut fat: Vec<u32> = Vec::new();
    for i in 0..109 {
        let off = 76 + i * 4;
        let fsect = u32::from_le_bytes([cfbf[off], cfbf[off + 1], cfbf[off + 2], cfbf[off + 3]]);
        if fsect >= FATSECT {
            continue;
        }
        let byte_off = (1 + fsect as usize).checked_mul(sec_sz)?;
        if byte_off + sec_sz > cfbf.len() {
            continue;
        }
        for k in (0..sec_sz).step_by(4) {
            let v = u32::from_le_bytes([
                cfbf[byte_off + k],
                cfbf[byte_off + k + 1],
                cfbf[byte_off + k + 2],
                cfbf[byte_off + k + 3],
            ]);
            fat.push(v);
        }
    }
    let dir_bytes = read_cfbf_chain(cfbf, sec_sz, &fat, first_dir_sect, sec_sz * 16)?;
    for chunk in dir_bytes.chunks_exact(128) {
        let name_len = u16::from_le_bytes([chunk[64], chunk[65]]) as usize;
        if !(2..=64).contains(&name_len) {
            continue;
        }
        let mut name_u16 = Vec::with_capacity(name_len / 2);
        for k in (0..name_len - 2).step_by(2) {
            name_u16.push(u16::from_le_bytes([chunk[k], chunk[k + 1]]));
        }
        let entry_name = String::from_utf16_lossy(&name_u16);
        if entry_name.contains("Ole10Native") {
            let start_sect = u32::from_le_bytes([chunk[116], chunk[117], chunk[118], chunk[119]]);
            let stream_sz = u64::from_le_bytes([
                chunk[120], chunk[121], chunk[122], chunk[123], chunk[124], chunk[125], chunk[126],
                chunk[127],
            ]) as usize;
            let raw_stream = read_cfbf_chain(cfbf, sec_sz, &fat, start_sect, stream_sz)?;
            return unwrap_ole10_native_stream(&raw_stream);
        }
    }
    None
}

fn read_cfbf_chain(
    cfbf: &[u8],
    sec_sz: usize,
    fat: &[u32],
    start_sect: u32,
    wanted_bytes: usize,
) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(wanted_bytes.min(cfbf.len()));
    let mut cur = start_sect;
    let mut guard = 0usize;
    while cur < FATSECT && out.len() < wanted_bytes && guard < 65_536 {
        let off = (1 + cur as usize).checked_mul(sec_sz)?;
        if off + sec_sz > cfbf.len() {
            break;
        }
        let remain = wanted_bytes - out.len();
        let copy_len = remain.min(sec_sz);
        out.extend_from_slice(&cfbf[off..off + copy_len]);
        cur = match fat.get(cur as usize) {
            Some(&nxt) => nxt,
            None => break,
        };
        guard += 1;
    }
    Some(out)
}

pub fn synthesize_ole_icon_rgba(
    kind: OleObjectKind,
    width: u32,
    height: u32,
) -> Vec<[u8; 4]> {
    let w = width.clamp(32, 512) as usize;
    let h = height.clamp(32, 512) as usize;
    let mut px = vec![[255u8, 255, 255, 0]; w * h];
    let (ar, ag, ab) = kind.badge_accent_rgb();

    let pad_x = (w / 6).max(4);
    let pad_top = (h / 10).max(3);
    let pad_bot = (h / 5).max(6);
    let doc_left = pad_x;
    let doc_right = w.saturating_sub(pad_x);
    let doc_top = pad_top;
    let doc_bot = h.saturating_sub(pad_bot);
    let fold = ((doc_right.saturating_sub(doc_left)) / 4).max(4);

    for y in doc_top..doc_bot {
        for x in doc_left..doc_right {
            let dx_fold = doc_right.saturating_sub(1).saturating_sub(x);
            let dy_fold = y.saturating_sub(doc_top);
            if dx_fold + dy_fold < fold {
                continue;
            }
            let is_fold_flap = dx_fold < fold && dy_fold < fold;
            let is_border = x == doc_left
                || x + 1 == doc_right
                || y == doc_top
                || y + 1 == doc_bot
                || (is_fold_flap && (dx_fold == fold - 1 || dy_fold == fold - 1));
            let color = if is_border {
                [0x90, 0xA4, 0xAE, 0xFF]
            } else if is_fold_flap {
                [0xEC, 0xEF, 0xF1, 0xFF]
            } else {
                [0xFA, 0xFB, 0xFC, 0xFF]
            };
            px[y * w + x] = color;
        }
    }

    let ribbon_top = doc_top + ((doc_bot.saturating_sub(doc_top)) * 2 / 5);
    let ribbon_bot = (ribbon_top + (h / 4).max(10)).min(doc_bot.saturating_sub(2));
    let ribbon_left = doc_left.saturating_sub(3);
    let ribbon_right = (doc_right + 2).min(w);
    for y in ribbon_top..ribbon_bot {
        for x in ribbon_left..ribbon_right {
            px[y * w + x] = [ar, ag, ab, 0xFF];
        }
    }

    let code = kind.short_badge_code();
    let glyph_h = 5usize;
    let glyph_w = 3usize;
    let scale = ((ribbon_bot.saturating_sub(ribbon_top)) / 8).clamp(1, 3);
    let total_code_w = code.len() * (glyph_w + 1) * scale;
    let start_x = (ribbon_left + ribbon_right)
        .saturating_sub(total_code_w)
        / 2;
    let start_y = ribbon_top
        + (ribbon_bot
            .saturating_sub(ribbon_top)
            .saturating_sub(glyph_h * scale))
            / 2;

    for (ci, ch) in code.chars().enumerate() {
        let mask = tiny_3x5_bitmap(ch);
        let gx0 = start_x + ci * (glyph_w + 1) * scale;
        for row in 0..glyph_h {
            for col in 0..glyph_w {
                if ((mask >> (14 - (row * 3 + col))) & 1) != 0 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let py = start_y + row * scale + sy;
                            let px_x = gx0 + col * scale + sx;
                            if py < h && px_x < w {
                                px[py * w + px_x] = [0xFF, 0xFF, 0xFF, 0xFF];
                            }
                        }
                    }
                }
            }
        }
    }

    px
}

fn tiny_3x5_bitmap(ch: char) -> u16 {
    match ch {
        'B' => 0x6BAE,
        'C' => 0x3923,
        'D' => 0x6B6E,
        'F' => 0x79A4,
        'H' => 0x5BED,
        'I' => 0x7497,
        'L' => 0x4927,
        'N' => 0x5FED,
        'O' => 0x2B6A,
        'P' => 0x6BA4,
        'S' => 0x388E,
        'T' => 0x7492,
        'V' => 0x5B6A,
        'X' => 0x5AAD,
        _ => 0x7B6F,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfbf_ole10_container_roundtrips_binary_payload_and_icon_poster() {
        let sample = b"CleanRoom OLE10 binary payload \x00\xFF\x42\x99".to_vec();
        let cfbf = build_cfbf_ole10_container("Report.pdf", "Report.pdf", &sample);
        assert_eq!(&cfbf[0..8], &CFBF_MAGIC);
        let extracted = extract_cfbf_ole10_payload(&cfbf).expect("extract ole10");
        assert_eq!(extracted.label, "Report.pdf");
        assert_eq!(extracted.data, sample);

        let icon = synthesize_ole_icon_rgba(OleObjectKind::PdfDocument, 96, 72);
        assert_eq!(icon.len(), 96 * 72);
        assert!(icon.iter().any(|p| p[3] == 255 && p[0] == 0xC6));
    }
}
