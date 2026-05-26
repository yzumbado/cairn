# P3: Python to Rust Port

Port the following Python module to idiomatic Rust. API must be equivalent.

## Source module (Python)

```python
"""Simple key-value store with TTL support."""
import time
from typing import Optional

class Store:
    def __init__(self):
        self._data = {}
        self._expiry = {}

    def set(self, key: str, value: str, ttl_seconds: Optional[int] = None):
        self._data[key] = value
        if ttl_seconds is not None:
            self._expiry[key] = time.time() + ttl_seconds
        elif key in self._expiry:
            del self._expiry[key]

    def get(self, key: str) -> Optional[str]:
        if key in self._expiry and time.time() > self._expiry[key]:
            del self._data[key]
            del self._expiry[key]
            return None
        return self._data.get(key)

    def delete(self, key: str) -> bool:
        if key in self._data:
            del self._data[key]
            self._expiry.pop(key, None)
            return True
        return False

    def keys(self) -> list:
        # Purge expired before returning
        now = time.time()
        expired = [k for k, exp in self._expiry.items() if now > exp]
        for k in expired:
            del self._data[k]
            del self._expiry[k]
        return list(self._data.keys())

    def len(self) -> int:
        return len(self.keys())
```

## Requirements

- Idiomatic Rust (not a line-by-line translation)
- All public methods tested
- TTL behavior: expired keys return None, don't appear in keys()
- Thread-safe not required (single-threaded is fine for v0)

## Verification

- `cargo build` passes
- `cargo test` passes (at least 6 tests: set/get, TTL expiry, delete, keys, len, overwrite)

## Scope constraints

- Library only, no CLI
- No persistence (in-memory only)
- No async
