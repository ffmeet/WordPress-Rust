fn main() {
    println!("cargo::rerun-if-changed=resources/admin.html");
    println!("cargo::rerun-if-changed=resources/admin");
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
}
