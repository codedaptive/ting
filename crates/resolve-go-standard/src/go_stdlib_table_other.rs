//! `GO_STDLIB_OTHER`: the standard-library table's rows for fmt, sort, container/heap, context, sync, testing,
//! log/slog, expvar, the encodings, hash, crypto, image, database/sql, flag, runtime, reflect and time (fork 4fdda779,
//! go-stdlib-methods.ts:24-225, `GO_STDLIB_METHODS`).

/// `(import path, type name, methods)`, the methods written as the fork writes them: space-separated
/// `name:params/results`, in the fork's order.
pub(crate) const GO_STDLIB_OTHER: &[(&str, &str, &str)] = &[
    ("fmt", "Stringer", "String:0/1"),
    ("fmt", "GoStringer", "GoString:0/1"),
    ("fmt", "Formatter", "Format:2/0"),
    ("fmt", "State", "Flag:1/1 Precision:0/2 Width:0/2 Write:1/2"),
    ("fmt", "Scanner", "Scan:2/1"),
    ("fmt", "ScanState", "Read:1/2 ReadRune:0/3 SkipSpace:0/0 Token:2/2 UnreadRune:0/1 Width:0/2"),
    ("sort", "Interface", "Len:0/1 Less:2/1 Swap:2/0"),
    ("container/heap", "Interface", "Len:0/1 Less:2/1 Pop:0/1 Push:1/0 Swap:2/0"),
    ("context", "Context", "Deadline:0/2 Done:0/1 Err:0/1 Value:1/1"),
    ("sync", "Locker", "Lock:0/0 Unlock:0/0"),
    ("sync", "Mutex", "Lock:0/0 TryLock:0/1 Unlock:0/0"),
    ("sync", "RWMutex", "Lock:0/0 RLock:0/0 RLocker:0/1 RUnlock:0/0 TryLock:0/1 TryRLock:0/1 Unlock:0/0"),
    ("testing", "TB", "ArtifactDir:0/1 Attr:2/0 Chdir:1/0 Cleanup:1/0 Context:0/1 Error:1/0 Errorf:2/0 Fail:0/0 \
        FailNow:0/0 Failed:0/1 Fatal:1/0 Fatalf:2/0 Helper:0/0 Log:1/0 Logf:2/0 Name:0/1 Output:0/1 Setenv:2/0 \
        Skip:1/0 SkipNow:0/0 Skipf:2/0 Skipped:0/1 TempDir:0/1 private:0/0"),
    ("testing", "T", "ArtifactDir:0/1 Attr:2/0 Chdir:1/0 Cleanup:1/0 Context:0/1 Deadline:0/2 Error:1/0 \
        Errorf:2/0 Fail:0/0 FailNow:0/0 Failed:0/1 Fatal:1/0 Fatalf:2/0 Helper:0/0 Log:1/0 Logf:2/0 Name:0/1 \
        Output:0/1 Parallel:0/0 Run:2/1 Setenv:2/0 Skip:1/0 SkipNow:0/0 Skipf:2/0 Skipped:0/1 TempDir:0/1 \
        private:0/0"),
    ("testing", "B", "ArtifactDir:0/1 Attr:2/0 Chdir:1/0 Cleanup:1/0 Context:0/1 Elapsed:0/1 Error:1/0 \
        Errorf:2/0 Fail:0/0 FailNow:0/0 Failed:0/1 Fatal:1/0 Fatalf:2/0 Helper:0/0 Log:1/0 Logf:2/0 Loop:0/1 \
        Name:0/1 Output:0/1 ReportAllocs:0/0 ReportMetric:2/0 ResetTimer:0/0 Run:2/1 RunParallel:1/0 \
        SetBytes:1/0 SetParallelism:1/0 Setenv:2/0 Skip:1/0 SkipNow:0/0 Skipf:2/0 Skipped:0/1 StartTimer:0/0 \
        StopTimer:0/0 TempDir:0/1 private:0/0"),
    ("testing", "F", "Add:1/0 ArtifactDir:0/1 Attr:2/0 Chdir:1/0 Cleanup:1/0 Context:0/1 Error:1/0 Errorf:2/0 \
        Fail:0/0 FailNow:0/0 Failed:0/1 Fatal:1/0 Fatalf:2/0 Fuzz:1/0 Helper:0/0 Log:1/0 Logf:2/0 Name:0/1 \
        Output:0/1 Setenv:2/0 Skip:1/0 SkipNow:0/0 Skipf:2/0 Skipped:0/1 TempDir:0/1 private:0/0"),
    ("log/slog", "Handler", "Enabled:2/1 Handle:2/1 WithAttrs:1/1 WithGroup:1/1"),
    ("log/slog", "JSONHandler", "Enabled:2/1 Handle:2/1 WithAttrs:1/1 WithGroup:1/1"),
    ("log/slog", "TextHandler", "Enabled:2/1 Handle:2/1 WithAttrs:1/1 WithGroup:1/1"),
    ("encoding", "BinaryMarshaler", "MarshalBinary:0/2"),
    ("encoding", "BinaryUnmarshaler", "UnmarshalBinary:1/1"),
    ("encoding", "TextMarshaler", "MarshalText:0/2"),
    ("encoding", "TextUnmarshaler", "UnmarshalText:1/1"),
    ("encoding/json", "Marshaler", "MarshalJSON:0/2"),
    ("encoding/json", "Unmarshaler", "UnmarshalJSON:1/1"),
    ("encoding/json", "RawMessage", "MarshalJSON:0/2 UnmarshalJSON:1/1"),
    ("encoding/xml", "Marshaler", "MarshalXML:2/1"),
    ("encoding/xml", "Unmarshaler", "UnmarshalXML:2/1"),
    ("encoding/gob", "GobEncoder", "GobEncode:0/2"),
    ("encoding/gob", "GobDecoder", "GobDecode:1/1"),
    ("expvar", "Var", "String:0/1"),
    ("hash", "Hash", "BlockSize:0/1 Reset:0/0 Size:0/1 Sum:1/1 Write:1/2"),
    ("hash", "Hash32", "BlockSize:0/1 Reset:0/0 Size:0/1 Sum:1/1 Sum32:0/1 Write:1/2"),
    ("hash", "Hash64", "BlockSize:0/1 Reset:0/0 Size:0/1 Sum:1/1 Sum64:0/1 Write:1/2"),
    ("crypto", "Signer", "Public:0/1 Sign:3/2"),
    ("crypto", "Decrypter", "Decrypt:3/2 Public:0/1"),
    ("crypto/elliptic", "Curve", "Add:4/2 Double:2/2 IsOnCurve:2/1 Params:0/1 ScalarBaseMult:1/2 ScalarMult:3/2"),
    ("crypto/cipher", "Block", "BlockSize:0/1 Decrypt:2/0 Encrypt:2/0"),
    ("crypto/cipher", "Stream", "XORKeyStream:2/0"),
    ("crypto/cipher", "AEAD", "NonceSize:0/1 Open:4/2 Overhead:0/1 Seal:4/1"),
    ("crypto/cipher", "BlockMode", "BlockSize:0/1 CryptBlocks:2/0"),
    ("image", "Image", "At:2/1 Bounds:0/1 ColorModel:0/1"),
    ("image", "PalettedImage", "At:2/1 Bounds:0/1 ColorIndexAt:2/1 ColorModel:0/1"),
    ("image/color", "Color", "RGBA:0/4"),
    ("image/color", "Model", "Convert:1/1"),
    ("database/sql", "Scanner", "Scan:1/1"),
    ("database/sql/driver", "Valuer", "Value:0/2"),
    ("database/sql/driver", "Driver", "Open:1/2"),
    ("database/sql/driver", "Conn", "Begin:0/2 Close:0/1 Prepare:1/2"),
    ("database/sql/driver", "Stmt", "Close:0/1 Exec:1/2 NumInput:0/1 Query:1/2"),
    ("database/sql/driver", "Tx", "Commit:0/1 Rollback:0/1"),
    ("database/sql/driver", "Rows", "Close:0/1 Columns:0/1 Next:1/1"),
    ("database/sql/driver", "Result", "LastInsertId:0/2 RowsAffected:0/2"),
    ("flag", "Value", "Set:1/1 String:0/1"),
    ("flag", "Getter", "Get:0/1 Set:1/1 String:0/1"),
    ("runtime", "Error", "Error:0/1 RuntimeError:0/0"),
    ("reflect", "Type", "Align:0/1 AssignableTo:1/1 Bits:0/1 CanSeq:0/1 CanSeq2:0/1 ChanDir:0/1 Comparable:0/1 \
        ConvertibleTo:1/1 Elem:0/1 Field:1/1 FieldAlign:0/1 FieldByIndex:1/1 FieldByName:1/2 FieldByNameFunc:1/2 \
        Fields:0/1 Implements:1/1 In:1/1 Ins:0/1 IsVariadic:0/1 Key:0/1 Kind:0/1 Len:0/1 Method:1/1 \
        MethodByName:1/2 Methods:0/1 Name:0/1 NumField:0/1 NumIn:0/1 NumMethod:0/1 NumOut:0/1 Out:1/1 Outs:0/1 \
        OverflowComplex:1/1 OverflowFloat:1/1 OverflowInt:1/1 OverflowUint:1/1 PkgPath:0/1 Size:0/1 String:0/1 \
        common:0/1 uncommon:0/1"),
    ("time", "Time", "Add:1/1 AddDate:3/1 After:1/1 AppendBinary:1/2 AppendFormat:2/1 AppendText:1/2 Before:1/1 \
        Clock:0/3 Compare:1/1 Date:0/3 Day:0/1 Equal:1/1 Format:1/1 GoString:0/1 GobDecode:1/1 GobEncode:0/2 \
        Hour:0/1 ISOWeek:0/2 In:1/1 IsDST:0/1 IsZero:0/1 Local:0/1 Location:0/1 MarshalBinary:0/2 \
        MarshalJSON:0/2 MarshalText:0/2 Minute:0/1 Month:0/1 Nanosecond:0/1 Round:1/1 Second:0/1 String:0/1 \
        Sub:1/1 Truncate:1/1 UTC:0/1 Unix:0/1 UnixMicro:0/1 UnixMilli:0/1 UnixNano:0/1 UnmarshalBinary:1/1 \
        UnmarshalJSON:1/1 UnmarshalText:1/1 Weekday:0/1 Year:0/1 YearDay:0/1 Zone:0/2 ZoneBounds:0/2"),
];
