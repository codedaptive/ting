// The compatibility facade binds the same signatures to its original row and error types.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_files {
    ($emit:ident) => {
        $emit! {
            /// Read file records and the disjoint index health categories.
            pub trait FileReads {
                fn all_files(&self) -> Result<Vec<FileRecord>, GraphError>;
                fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, GraphError>;
                fn file_hashes(&self) -> Result<Vec<(String, String)>, GraphError>;
                fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, GraphError>;
                fn dominant_file(&self) -> Result<Option<DominantFileResult>, GraphError>;

                /// The number of files the fork's `getIndexHealth` lists, as needing a re-index or as having parse errors
                /// (`missing_symbols`): the `not-indexed` files, whose symbols are missing. This default
                /// decodes every file of `all_files`, so implementors outside store compile unchanged; `Store` decodes only the
                /// rows its prefilter keeps, and `LayeredStore` merges its layers' counts.
                fn failed_parse_count(&self) -> Result<usize, GraphError> {
                    Ok(self.all_files()?.iter().filter(|file| missing_symbols(file).is_some()).count())
                }

                /// The number of files stored with no symbols because no extractor reads them
                /// (`is_no_extractor`), disjoint from `failed_parse_count`. This default decodes every file of `all_files`, so
                /// implementors outside store compile unchanged; `Store` decodes only the rows its prefilter keeps, and
                /// `LayeredStore` merges its layers' counts.
                fn no_extractor_count(&self) -> Result<usize, GraphError> {
                    Ok(self.all_files()?.iter().filter(|file| is_no_extractor(file)).count())
                }

                /// The number of files read only by the fallback walker (`is_fallback_only`), disjoint from
                /// `failed_parse_count` and `no_extractor_count`. This default decodes every file of `all_files`, so implementors
                /// outside store compile unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges
                /// its layers' counts.
                fn fallback_only_count(&self) -> Result<usize, GraphError> {
                    Ok(self.all_files()?.iter().filter(|file| is_fallback_only(file)).count())
                }

                /// The files `no_extractor_count` counts, keyed by lowercase extension (`extension_key`); a file with no
                /// extension is left out. This default decodes every file of `all_files`, so implementors outside store compile
                /// unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges its layers' maps.
                fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
                    Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_no_extractor(file))))
                }

                /// The files `fallback_only_count` counts, keyed by lowercase extension (`extension_key`); a file with no
                /// extension is left out. This default decodes every file of `all_files`, so implementors outside store compile
                /// unchanged; `Store` decodes only the rows its prefilter keeps, and `LayeredStore` merges its layers' maps.
                fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
                    Ok(tally_by_extension(self.all_files()?.iter().filter(|file| is_fallback_only(file))))
                }

                /// The paths of the files stored with no symbols because they are over the size limit (`is_size_exceeded`),
                /// disjoint from `failed_parse_count`, `no_extractor_count` and `fallback_only_count`, sorted and without repeats.
                /// Paths, not a count: tools keeps only those `source_files::is_code_file` accepts, since only source files count
                /// (SPEC rule 46), and a per-extension map would drop extensionless names such as `conf/routes`. This default
                /// decodes every file of `all_files`, so implementors outside store compile unchanged; `Store` decodes only the
                /// rows its prefilter keeps, and `LayeredStore` merges its layers' paths.
                fn size_exceeded_paths(&self) -> Result<Vec<String>, GraphError> {
                    let mut paths: Vec<String> =
                        self.all_files()?.into_iter().filter(is_size_exceeded).map(|file| file.path).collect();
                    paths.sort();
                    paths.dedup();
                    Ok(paths)
                }
            }

            /// Write, replace or remove a group of file rows atomically.
            pub trait FileWrites {
                fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, GraphError>;
                fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, GraphError>;
                fn delete_file_rows(&self, path: &str) -> Result<usize, GraphError>;
            }

            /// Identify the layer and read its change stamps.
            pub trait IndexLayer {
                /// The layer's identity: its database file.
                fn layer_id(&self) -> LayerId;
                /// Moves on with every committed write transaction (`Store::revision`).
                fn revision(&self) -> Result<u64, GraphError>;
                /// Moves on only when a commit changed index rows (`Store::content_revision`).
                fn content_revision(&self) -> Result<u64, GraphError>;
                /// The greatest file `indexed_at`, or `None` with no files (`Store::last_indexed_at`).
                fn last_indexed_at(&self) -> Result<Option<i64>, GraphError>;
            }
        }
    };
}
