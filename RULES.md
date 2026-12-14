# Port rules

Behavior the port must keep exactly, learned from corrections. Every agent prompt rust-anything writes includes these rules. Edit them by hand, or add one with `rust-anything rules --add`.

- Do not cut over (enable) a unit whose bench speedup is below 1: it is slower as its callers call it. app/Text/compress_whitespace measured 0.096x (379 ns in PHP preg_replace vs 3927 ns across the FFI bridge), so it stays gated and off; a leaf function whose whole job is one preg_replace cannot pay for a JSON round trip per call. Port a bigger unit (the function together with its callers) instead, so one call does more work.
