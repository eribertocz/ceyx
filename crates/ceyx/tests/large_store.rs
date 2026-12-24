//! A store larger than the memory of its process, backed up, checked and restored by the built
//! executable (STO-11.17, storage-upkeep test case 50). The bound is that of the system on the data
//! of a process, `ulimit -d`, which Linux alone holds to.
#![cfg(target_os = "linux")]

#[cfg(test)]
#[path = "large_store/bounded.rs"]
mod bounded;

#[cfg(test)]
#[path = "invented/installation.rs"]
mod installation;
