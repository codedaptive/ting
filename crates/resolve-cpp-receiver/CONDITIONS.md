# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- match_cpp_receiver_call selects run at 0.85 for a C chain: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call leaves the call open for a C receiver call: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call leaves the call open for a C bare call: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call refuses a project target for a C++ call on a standard type: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call leaves the call open for the same name as no call: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call selects open at 0.9 for a C++ bare call of the caller's class: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
- match_cpp_receiver_call leaves the call open for a C++ name of neither shape: tests/match_cpp_receiver_call.rs::resolves_match_cpp_receiver_call
