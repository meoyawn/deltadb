// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::error_chain_contains::<deltadb::client::LocalTimelineResetUnavailableError>
// Address: 0x106d5d018; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs8hsSsqM5tuH_9delta_app20error_chain_containsNtNtCs3D23YHuNlAj_7deltadb6client34LocalTimelineResetUnavailableErrorEB2_() -> u64
{
  let mut v1: [i64; 2]; // stack - 0x70 | x0
  let mut v2: i64; // stack - 0x50 | x8
  let mut v3: *mut i64; // x0 | x19
  let mut v4: i64; // x1 | x8
  let mut v5: u64; // x19
  let mut v6: *mut *const (); // pc | x24
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: i64; // stack - 0x60 | x8
  let mut v9: i64; // stack - 0x48 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
  v4 = SUB168(v7,8);
  v3 = SUB168(v7,0);
  loop {
    v5 = 0;
    if v3 == core::ptr::null_mut__ {
// label_106d5d0f8:
      if (v1[0] != 0 && (v8 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v8 << 4,8);
      }
      return v5;
    }
    v6 = *((v4 + 0x38) as *mut *mut *const ());
    (*v6)(&mut v2,v3);
    if (v9 == 0x64d53280e4f5671 && v2 == -0x64ed2b48cd26c2d6 || ((((*v6)(&mut v2,v3), v9 == 0x72e2e2867149babd && v2 == -0x2a7d1dafa962703f && (*(&mut v3[1] as *mut u8) == b'\t')) && (v4 = *v3, __RINvCs8hsSsqM5tuH_9delta_app20error_chain_containsNtNtCs3D23YHuNlAj_7deltadb6client34LocalTimelineResetUnavailableErrorEB2_(v4 + 0x10) & 1 != 0)))) {
      v5 = 1;
      /* kuna: unstructured goto to label_106d5d0f8 */ panic!("kuna: unstructured goto to label_106d5d0f8");
    }
    v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v4 = SUB168(v7,8);
    v3 = SUB168(v7,0);
  }
}
