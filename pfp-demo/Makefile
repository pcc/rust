pfp_ptr: pfp_ptr.rs Makefile
	PATH=../build/aarch64-unknown-linux-gnu/stage0/lib/rustlib/aarch64-unknown-linux-gnu/bin/gcc-ld:$$PATH ../build/aarch64-unknown-linux-gnu/stage1/bin/rustc pfp_ptr.rs --crate-type bin -Ctarget-feature=+pauth -Clink-arg=-fuse-ld=lld -O
