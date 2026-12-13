//! Spring test requests through store synthesis (fork 4fdda779 tier-synthesizer.ts:912-1218,
//! callback-synthesizer.ts:5365). Fixtures are reduced from spring-petclinic's OwnerController and tests.

use ::shared_model::{EdgeKind, NodeKind, Provenance};
use crate::support::synth_index::SynthIndex;

const CONTROLLER: &str = "src/main/java/demo/OwnerController.java";
const TEST: &str = "src/test/java/demo/OwnerControllerTests.java";
const CLIENT: &str = "src/main/java/demo/Client.java";

const CONTROLLER_SOURCE: &str = r#"package demo;
import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.*;
@Controller
class OwnerController {
    @GetMapping("/owners/new")
    public String initCreationForm() { return "form"; }
    @PostMapping("/owners/new")
    public String processCreationForm() { return "form"; }
    @GetMapping("/owners/{ownerId}")
    public String showOwner() { return "owner"; }
    @GetMapping("/owners/find")
    public String initFindForm() { return "find"; }
    @RequestMapping("/any/path")
    public String anyPath() { return "any"; }
    @GetMapping("/literal/fixed")
    public String literal() { return "literal"; }
    @GetMapping("/tie/{first}")
    public String first() { return "first"; }
    @GetMapping("/tie/{second}")
    public String second() { return "second"; }
}
"#;

const TEST_SOURCE: &str = r#"package demo;
import org.junit.jupiter.api.Test;
import org.springframework.test.web.servlet.MockMvc;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.*;
class OwnerControllerTests {
    MockMvc mockMvc;
    @Test void initCreationForm() throws Exception {
        mockMvc.perform(get("/owners/new"));
        mockMvc.perform(get("/owners/new"));
    }
    @Test void processCreationFormSuccess() throws Exception {
        mockMvc.perform(post("/owners/new").param("firstName", "Joe"));
    }
    @Test void showOwner() throws Exception {
        mockMvc.perform(get("/owners/{ownerId}", 1));
    }
    @Test void anyMethod() throws Exception {
        mockMvc.perform(delete("/any/path"));
    }
    @Test void missing() throws Exception {
        mockMvc.perform(get("/owners/{ownerId}/missing", 1));
    }
    @Test void wrongMethod() throws Exception {
        mockMvc.perform(delete("/owners/find"));
    }
    @Test void holeIsNotLiteral() throws Exception {
        mockMvc.perform(get("/literal/{name}", "fixed"));
    }
    @Test void tiedRoutes() throws Exception {
        mockMvc.perform(get("/tie/value"));
    }
}
"#;

const CLIENT_SOURCE: &str = r#"package demo;
import org.springframework.test.web.servlet.MockMvc;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.*;
class Client {
    MockMvc mockMvc;
    void notATest() throws Exception {
        mockMvc.perform(get("/owners/new"));
    }
}
"#;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_synthesis_test_request_spring_routes", || {
        let index = SynthIndex::with_frameworks(
            &[(CONTROLLER, CONTROLLER_SOURCE), (TEST, TEST_SOURCE), (CLIENT, CLIENT_SOURCE)],
            &[("build.gradle", "plugins { id 'org.springframework.boot' version '3.2.0' }\n")],
        );
        let mut routes: Vec<_> = index.store().nodes_by_kind(NodeKind::Route).unwrap().into_iter()
            .map(|n| (n.name, n.file_path, n.start_line)).collect();
        routes.sort();
        assert_eq!(routes, [
            ("ANY /any/path".into(), CONTROLLER.into(), 14),
            ("GET /literal/fixed".into(), CONTROLLER.into(), 16),
            ("GET /owners/find".into(), CONTROLLER.into(), 12),
            ("GET /owners/new".into(), CONTROLLER.into(), 6),
            ("GET /owners/{ownerId}".into(), CONTROLLER.into(), 10),
            ("GET /tie/{first}".into(), CONTROLLER.into(), 18),
            ("GET /tie/{second}".into(), CONTROLLER.into(), 20),
            ("POST /owners/new".into(), CONTROLLER.into(), 8),
        ]);

        index.synthesize();
        let edges: Vec<_> = index.synthesized().into_iter().filter(|e| {
            e.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some("test-request")
        }).collect();
        let mut rows: Vec<_> = edges.iter().map(|e| {
            assert_eq!(e.kind, EdgeKind::Calls);
            assert_eq!(e.provenance, Some(Provenance::Heuristic));
            let source = index.store().node_by_id(&e.source).unwrap().unwrap();
            let target = index.store().node_by_id(&e.target).unwrap().unwrap();
            assert_eq!(source.kind, NodeKind::Method);
            assert_eq!(source.file_path, TEST);
            assert_eq!(target.kind, NodeKind::Route);
            (source.name, target.name, e.line)
        }).collect();
        rows.sort();
        assert_eq!(rows, [
            ("anyMethod".into(), "ANY /any/path".into(), Some(18)),
            ("initCreationForm".into(), "GET /owners/new".into(), Some(8)),
            ("processCreationFormSuccess".into(), "POST /owners/new".into(), Some(12)),
            ("showOwner".into(), "GET /owners/{ownerId}".into(), Some(15)),
        ]);
        let show = edges.iter().find(|e| e.line == Some(15)).unwrap();
        assert_eq!(serde_json::to_value(show.metadata.as_ref().unwrap()).unwrap(), serde_json::json!({
            "synthesizedBy": "test-request",
            "channel": "http",
            "callee": "get",
            "method": "GET",
            "href": "/owners/${…}",
            "registeredAt": "src/main/java/demo/OwnerController.java:10"
        }));
    }),
];
