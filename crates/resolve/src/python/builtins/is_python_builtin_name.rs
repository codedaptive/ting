use super::PYTHON_BUILT_IN_TYPES;

const BUILT_INS_BESIDE_TYPES: &str = "
    abs aiter all anext any ascii bin breakpoint callable chr classmethod compile complex delattr dir divmod
    enumerate eval exec filter format getattr globals hasattr hash help hex id input isinstance issubclass iter
    len locals map max memoryview min next oct open ord pow print property range repr reversed round setattr
    slice sorted staticmethod sum type vars zip
    False None True NotImplemented Ellipsis copyright credits exit license quit
    ArithmeticError AssertionError AttributeError BaseException BaseExceptionGroup BlockingIOError
    BrokenPipeError BufferError BytesWarning ChildProcessError ConnectionAbortedError ConnectionError
    ConnectionRefusedError ConnectionResetError DeprecationWarning EOFError EncodingWarning EnvironmentError
    Exception ExceptionGroup FileExistsError FileNotFoundError FloatingPointError FutureWarning GeneratorExit
    IOError ImportError ImportWarning IndentationError IndexError InterruptedError IsADirectoryError KeyError
    KeyboardInterrupt LookupError MemoryError ModuleNotFoundError NameError NotADirectoryError
    NotImplementedError OSError OverflowError PendingDeprecationWarning PermissionError ProcessLookupError
    PythonFinalizationError RecursionError ReferenceError ResourceWarning RuntimeError RuntimeWarning
    StopAsyncIteration StopIteration SyntaxError SyntaxWarning SystemError SystemExit TabError TimeoutError
    TypeError UnboundLocalError UnicodeDecodeError UnicodeEncodeError UnicodeError UnicodeTranslateError
    UnicodeWarning UserWarning ValueError Warning WindowsError ZeroDivisionError
    __annotations__ __build_class__ __builtins__ __cached__ __class__ __debug__ __doc__ __file__ __import__
    __loader__ __name__ __package__ __path__ __spec__";

pub(crate) fn is_python_builtin_name(name: &str) -> bool {
    PYTHON_BUILT_IN_TYPES.contains(&name)
        || BUILT_INS_BESIDE_TYPES.split_ascii_whitespace().any(|built_in| built_in == name)
}
