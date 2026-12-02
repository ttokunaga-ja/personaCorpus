use std::{fs, path::Path, process::Command};

pub fn set_available(command: &mut Command, temp: &Path, root: &Path, bytes: u64) {
    let source = temp.join("space.c");
    let library = temp.join("space.so");
    fs::write(
        &source,
        r#"
#define _GNU_SOURCE
#include <sys/statvfs.h>
#include <dlfcn.h>
#include <stdlib.h>
#include <string.h>
int statvfs(const char *path, struct statvfs *out) {
    static int (*real_call)(const char *, struct statvfs *);
    if (!real_call) real_call=dlsym(RTLD_NEXT,"statvfs");
    int result=real_call(path,out);
    const char *target=getenv("TEST_SPACE_PATH");
    if (!result && target && !strcmp(path,target)) {
        out->f_bavail=strtoull(getenv("TEST_SPACE_BYTES"),NULL,10)/out->f_frsize;
        out->f_bfree=out->f_bavail;
    }
    return result;
}
"#,
    )
    .unwrap();
    let output = Command::new("cc")
        .args(["-shared", "-fPIC"])
        .arg(&source)
        .arg("-o")
        .arg(&library)
        .arg("-ldl")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    command
        .env("LD_PRELOAD", library)
        .env("TEST_SPACE_PATH", root)
        .env("TEST_SPACE_BYTES", bytes.to_string());
}
