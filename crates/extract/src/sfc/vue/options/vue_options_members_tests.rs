// codechi:test zut
//! The fork's `vue-options-api.test.ts` "vueOptionsMembers".

use super::vue_options_members;

fn names(script: &str) -> Vec<String> {
    let units: Vec<u16> = script.encode_utf16().collect();
    vue_options_members(&units).into_iter().map(|m| m.name).collect()
}

#[test]
fn names_every_function_an_options_object_declares() {
    let script = r#"
import { mapActions } from 'vuex'
export default {
  name: 'Login',
  props: { redirect: String },
  data() {
    return { loading: false }
  },
  computed: {
    title() { return 'Sign in' },
    fullName: {
      get() { return this.first },
      set(v) { this.first = v }
    },
    ...mapGetters(['user'])
  },
  watch: {
    $route: { handler(route) { this.redirect = route.query.redirect }, immediate: true },
    'form.email'(value) { this.check(value) },
    loading: 'onLoading'
  },
  created() { this.init() },
  mounted: function () { this.focus() },
  methods: {
    ...mapActions(['login']),
    async handleLogin() { await this.login() },
    validate: (value) => value.length > 0,
    reset: function () {},
    [DYNAMIC]() {}
  }
}
"#;
    let want = ["data", "title", "fullName", "$route", "form.email", "created", "mounted", "handleLogin", "validate", "reset"];
    assert_eq!(names(script), want);
}

#[test]
fn reads_define_component_vue_extend_and_vue_component_and_nothing_without_an_options_object() {
    assert_eq!(names("export default defineComponent({ setup() { return {} } })"), ["setup"]);
    assert_eq!(names("export default Vue.extend({ methods: { go() {} } })"), ["go"]);
    assert_eq!(names("export default Vue.component('x-btn', { methods: { tap() {} } })"), ["tap"]);
    assert!(names("const x = { methods: { go() {} } }\nexport default x").is_empty());
}

#[test]
fn offsets_run_from_the_key_to_the_member_s_end() {
    let script = "export default { mounted() { go() }, methods: { a: () => 1 } }";
    let units: Vec<u16> = script.encode_utf16().collect();
    let spans: Vec<(usize, usize)> = vue_options_members(&units).into_iter().map(|m| (m.start, m.end)).collect();
    assert_eq!(spans, [(17, 35), (48, 59)]);
}
