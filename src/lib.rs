#![cfg_attr(all(not(feature = "std"), not(feature = "tokio")), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
#![doc = include_str!("../README.md")]

extern crate alloc;

pub mod coroutines;
pub mod io;
pub mod notification;
pub mod runtimes;
