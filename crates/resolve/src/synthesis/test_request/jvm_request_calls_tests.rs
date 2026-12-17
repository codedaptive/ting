// codechi:test zut
//! `jvm_request_calls` (4fdda779 tier-synthesizer.ts:922-929, 1160-1176).

use super::jvm_request_calls;

const BUILDERS: &str = r#"import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.*;
mockMvc.perform(get("/a"));
mockMvc.perform(MockMvcRequestBuilders.post("/b"));
mockMvc.perform(multipart("/c"));
mockMvc.perform(request(HttpMethod.PATCH, "/d"));
map.get("k");
"#;

const CLIENTS: &str = r#"mockMvc.get("/x")
get("/y")
webTestClient.post().uri("/z")
given().when().delete("/w")
RestAssured.get("/v")
restTemplate.getForEntity("/u", String.class)
testRestTemplate.exchange("/t", HttpMethod.PUT, entity, String.class)
restTemplate.exchange(url)
restTemplate.headForHeaders("/h")
"#;

#[test]
fn zut_jvm_request_calls_finds_spring_requests_in_pass_order() {
    for (source, expected) in [
        (
            BUILDERS,
            vec![
                ("get", "get", "get("),
                ("post", "post", "MockMvcRequestBuilders.post("),
                ("multipart", "post", "multipart("),
                ("request", "PATCH", "request(HttpMethod.PATCH,"),
            ],
        ),
        // No MockMvcRequestBuilders: a bare `get(` is not MockMvc's.
        (
            CLIENTS,
            vec![
                ("mockMvc.get", "get", "mockMvc.get("),
                ("post().uri", "post", ".post().uri("),
                ("delete", "delete", ".when().delete("),
                ("get", "get", "RestAssured.get("),
                (
                    "restTemplate.getForEntity",
                    "GET",
                    "restTemplate.getForEntity(",
                ),
                ("restTemplate.exchange", "PUT", "testRestTemplate.exchange("),
            ],
        ),
    ] {
        let read: Vec<_> = jvm_request_calls(source)
            .iter()
            .map(|call| {
                (
                    call.callee.clone(),
                    call.method.clone(),
                    source[call.index..call.arg_at].to_string(),
                )
            })
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(c, m, t)| (c.to_string(), m.to_string(), t.to_string()))
            .collect();
        assert_eq!(read, expected);
    }
}
