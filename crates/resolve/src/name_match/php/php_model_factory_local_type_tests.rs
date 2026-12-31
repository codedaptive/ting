// codechi:test rit
//! The Eloquent model a PHP local holds from a static factory call (fork `name-matcher.ts:9433-9460`).

use super::php_fixture::{php, project};
use super::php_model_factory_local_type::php_model_factory_local_type;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

const CALLER: &str = "<?php
namespace App;
use App\\Models\\Post;
class T {
    function f() {
        $post = Post::query()->create([]);
        $post->save();
        $copy = $post;
        $copy->save();
        $plain = Plain::find(1);
        $plain->x();
        $user = $other = User::firstOrCreate([]);
        $user->x();
        $post == Post::find(1);
        $post->again();
    }
    function g() {
        $post->late();
    }
}
";
const MODEL: &str = "<?php\nnamespace App;\nuse Illuminate\\Database\\Eloquent\\Model;\nclass User extends Model {\n}\n";

/// Each row: the receiver, the line it is called on, and the model class name it holds.
#[test]
fn the_nearest_assignment_in_the_function_names_a_model() {
    let ctx = project(
        &[
            ("t.php", CALLER),
            ("post.php", "<?php\nnamespace App\\Models;\nclass Post extends \\Illuminate\\Database\\Eloquent\\Model {\n}\n"),
            ("user.php", MODEL),
            ("plain.php", "<?php\nnamespace App;\nclass Plain {\n}\n"),
        ],
        vec![
            php(NodeKind::Method, "App::T::f", "t.php", 5, 16),
            php(NodeKind::Method, "App::T::g", "t.php", 17, 19),
            php(NodeKind::Class, "App\\Models::Post", "post.php", 3, 4),
            php(NodeKind::Class, "App::User", "user.php", 4, 5),
            php(NodeKind::Class, "App::Plain", "plain.php", 3, 4),
        ],
    );
    let rows = [
        ("post", 7, Some("Post")),
        ("copy", 9, None),
        ("plain", 11, None),
        ("user", 13, Some("User")),
        // `==` is no assignment: the one above it decides.
        ("post", 15, Some("Post")),
        // Another function's assignment does not reach.
        ("post", 18, None),
        ("unknown", 7, None),
        ("$post", 7, None),
    ];
    for (receiver, line, expected) in rows {
        let r = uref("caller", "x", EdgeKind::Calls.into(), "t.php", Language::Php, line);
        assert_eq!(php_model_factory_local_type(receiver, &r, &ctx), expected.map(String::from), "{receiver}:{line}");
    }
}
