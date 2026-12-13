//! The steps that each target of a book runs on its own copy of the book
//! before the writer. The diagrams and the charts come first, then the
//! filters.

use super::*;
use crate::native::trust::TrustedScripts;
use crate::settings::Filter;

pub(super) struct BookFilters {
    settings: Settings,
    chapters: Vec<weavon::Text>,
    citeproc_from: weavon::Text,
    toc: Option<bool>,
    number_sections: Option<bool>,
    data_dir: String,
}

impl BookFilters {
    pub(super) fn new(
        config: &ResolvedConfig,
        cli: &BookCli,
        scripts: Option<Arc<TrustedScripts>>,
        chapters: &[String],
    ) -> Self {
        let settings = Settings {
            sandbox: cli.sandbox,
            filters: config
                .filters
                .iter()
                .cloned()
                .map(Filter::Json)
                .chain(config.lua_filters.iter().cloned().map(Filter::Lua))
                .chain(cli.filters.iter().cloned())
                .collect(),
            native: crate::native::NativeSettings {
                mode: CompatMode::Native,
                offline: cli.offline || crate::native::offline_from_env(),
                trusted: scripts,
                filter_api: cli.filter_api.or_else(|| {
                    config
                        .filter_api
                        .as_deref()
                        .and_then(crate::native::FilterApiVersion::parse)
                }),
                ..Default::default()
            },
            ..Settings::default()
        };
        let from = config.from.as_deref().unwrap_or("markdown");
        BookFilters {
            settings,
            chapters: chapters.iter().map(|path| path.as_str().into()).collect(),
            citeproc_from: formats::format_spec_with_mode(from, CompatMode::Native).name,
            toc: config.toc,
            number_sections: config.number_sections,
            data_dir: crate::default_user_data_dir(),
        }
    }

    pub(super) fn run(
        &self,
        doc: Pandoc,
        target: &TargetConfig,
        output_path: &Path,
        extensions: Extensions,
        context: &mut Context,
    ) -> Result<Pandoc> {
        if self.settings.filters.is_empty() {
            return Ok(doc);
        }
        let format = match FormatId::from_name(&target.format) {
            Some(FormatId::Pdf) => FormatId::Latex.as_str(),
            _ => target.format.as_str(),
        };
        let mut settings = self.settings.clone();
        settings.output_file = Some(output_path.to_string_lossy().into_owned());
        let mut reader_options = ReaderOptions::default();
        reader_options.extensions = extensions;
        reader_options.native_features = true;
        let mut writer_options = WriterOptions::default();
        writer_options.extensions = default_extensions(format);
        writer_options.native_features = true;
        let epub = matches!(
            FormatId::from_name(format),
            Some(FormatId::Epub | FormatId::Epub2 | FormatId::Epub3)
        );
        writer_options.table_of_contents = target.toc.or(self.toc).unwrap_or(epub);
        writer_options.number_sections = target
            .number_sections
            .or(self.number_sections)
            .unwrap_or(false);
        if let Some(scripts) = &settings.native.trusted {
            context.set_start_guard(scripts.clone());
        }
        context.state.input_files.clone_from(&self.chapters);
        context.state.output_file = settings.output_file.as_deref().map(Into::into);
        context.state.data_dirs = crate::pandoc_data_dirs()
            .into_iter()
            .map(Into::into)
            .collect();
        with_one_file_conversion_host(context, &settings, |context| {
            crate::convert::apply_filters(
                &settings,
                &self.data_dir,
                &format.into(),
                &self.citeproc_from,
                doc,
                &reader_options,
                &writer_options,
                context,
            )
        })
    }
}

fn with_one_file_conversion_host<T>(
    context: &mut Context,
    settings: &Settings,
    body: impl FnOnce(&mut Context) -> T,
) -> T {
    let book_host = context.replace_host(Box::new(crate::native_host(settings, &[])));
    let result = body(context);
    context.replace_host(book_host);
    result
}

/// Draws the diagrams and the charts of `doc` for the writer of `format`.
pub(super) fn expand_target_figures(
    doc: &mut Pandoc,
    format: &str,
    extensions: Extensions,
    canonical_project_root: &Path,
    persistent_cache: Option<&PersistentCache>,
    ctx: &mut Context,
) -> Result<()> {
    let Some(diag_out) = DiagramOutput::for_writer(format) else {
        return Ok(());
    };
    if extensions.contains(Extension::XDiagrams) {
        let diag_opts = DiagramOptions {
            output: diag_out,
            ..DiagramOptions::default()
        };
        expand_diagrams_with_cache(doc, &diag_opts, persistent_cache, ctx)?;
    }
    if extensions.contains(Extension::XCharts) {
        let root_str = canonical_project_root.to_string_lossy().into_owned();
        let chart_opts = ChartOptions {
            output: diag_out,
            base_dir: Some(root_str.clone()),
            root: Some(root_str),
            allow_outside_root: false,
            ..ChartOptions::default()
        };
        expand_charts(doc, &chart_opts, ctx)?;
    }
    Ok(())
}
