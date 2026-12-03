# air/OS Mobile Kit

`MobileKit.h` is Mobile Kit version 3 from the air/OS Haiku fork (MIT license),
header-only. The copy lets WordCraft build with Haiku sysroots that predate
Mobile Kit. It comes first on the include path, so an SDK
with an older `MobileKit.h` does not override it.

[Upstream header at fd6760ec84](https://github.com/airos-works/haiku/blob/fd6760ec84510e306821b638fffeb90de5fc1ca6/headers/os/MobileKit.h)
(branch `mobile-views`): 1b43406 plus "Mobile Kit: the window skin in a TLS
slot, not a thread_local". The `thread_local` of earlier copies must not come
back: Haiku's runtime_loader has no static TLS block, and a Rust program that
links the header through C++ is a PIE whose linker relaxes the access, to an
`R_X86_64_TPOFF64` relocation ("Troubles relocating: Bad data" at start) or
an `%fs:` local-exec access that writes below the thread's TLS slot array.
Check a build with `readelf -rW BIN | grep TPOFF64` and
`objdump -d BIN | grep '%fs:'`.
