// Distilled from dart-lang/path lib/path.dart and lib/src/context.dart.

library;

import 'dart:math' as math;

import 'style.dart';

Context createInternal() => Context._internal();

/// An instantiable class for manipulating paths.
class Context {
  /// Create a [Context] to be used internally within path.
  Context._internal()
      : style = Style.platform,
        _current = null;

  Context._(this.style, this._current);

  /// The style of path that this context works with.
  final Style style;

  final String? _current;

  /// The current directory that relative paths are relative to.
  String get current => _current ?? '.';

  String basename(String path) => math.max(0, path.length).toString();
}
