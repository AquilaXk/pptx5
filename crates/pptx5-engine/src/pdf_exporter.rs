#![forbid(unsafe_code)]
//! `PresentationSession` PDF export facade delegating to the unified PDF 1.7 writer in
//! [`crate::pdf_vector_writer`] (vector Bezier paths, images/SMask, tables, charts, and
//! searchable Unicode text layer via `/ToUnicode` CMap).

use crate::pdf_vector_writer::{
    write_unified_pdf_document, PdfSlidePayload, PdfVectorExportOptions,
};
use crate::{EngineError, PresentationSession, SceneQuery};

impl PresentationSession {
    /// Exports all slides in the presentation to a byte-deterministic multi-page vector
    /// `%PDF-1.7` document with a real searchable Unicode text layer (`/ToUnicode` CMap).
    pub fn export_vector_pdf(&self) -> Result<Vec<u8>, EngineError> {
        self.export_vector_pdf_with_options(&PdfVectorExportOptions::default())
    }

    /// Exports all slides in the presentation to a multi-page vector `%PDF-1.7` document
    /// using custom [`PdfVectorExportOptions`].
    pub fn export_vector_pdf_with_options(
        &self,
        opts: &PdfVectorExportOptions,
    ) -> Result<Vec<u8>, EngineError> {
        let slide_count = self.slide_count();
        let mut prepared = Vec::with_capacity(slide_count);
        for s_idx in 0..slide_count {
            let ctx = self.get_cached_slide_context(s_idx)?;
            let out = self.execute_render_query(s_idx, &SceneQuery::full_render())?;
            let media = self.decode_slide_media_map_at_dpi(s_idx, 150.0)?;
            let notes = self.notes_slide_text(s_idx);
            prepared.push((ctx, out, media, notes));
        }

        let payloads: Vec<PdfSlidePayload<'_>> = prepared
            .iter()
            .map(|(ctx, out, media, notes)| PdfSlidePayload {
                bg_color: ctx.background,
                bg_fill: ctx.background_fill.clone(),
                nodes: &out.nodes,
                arena: &out.arena,
                media,
                notes: notes.as_deref(),
            })
            .collect();

        let mut font_reg = self.font_registry.borrow_mut();
        Ok(write_unified_pdf_document(
            (self.slide_width, self.slide_height),
            &payloads,
            opts,
            Some(&mut *font_reg),
        ))
    }
}
