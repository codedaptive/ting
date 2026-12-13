//! Whether a project uses Spring (fork 4fdda779 src/resolution/frameworks/java.ts:24-59).

use ::resolve_base_model::context::ResolutionContext;

/// The root build files whose text names Spring, read in this order.
const BUILD_FILES: &[&str] = &["pom.xml", "build.gradle", "build.gradle.kts"];
/// What a Spring build file holds.
const BUILD_MARKERS: &[&str] = &["spring-boot", "springframework"];
/// Annotations whose presence in an indexed `.java` file marks a Spring project with no Spring build file.
const ANNOTATIONS: &[&str] = &["@SpringBootApplication", "@RestController", "@Service", "@Repository"];

/// A root `pom.xml`, `build.gradle` or `build.gradle.kts` naming `spring-boot` or `springframework`; else any indexed
/// `.java` file holding one of the Spring stereotype annotations. Kotlin sources are not scanned, as in the fork.
pub(crate) fn detect_spring(ctx: &dyn ResolutionContext) -> bool {
    let holds = |text: Option<String>, markers: &[&str]| {
        text.is_some_and(|text| markers.iter().any(|marker| text.contains(marker)))
    };
    BUILD_FILES.iter().any(|file| holds(ctx.read_file(file), BUILD_MARKERS))
        || ctx
            .get_all_files()
            .iter()
            .filter(|file| file.ends_with(".java"))
            .any(|file| holds(ctx.read_file(file), ANNOTATIONS))
}
