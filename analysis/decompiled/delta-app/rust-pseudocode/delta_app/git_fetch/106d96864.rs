// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::git_fetch::preferred_fetch_should_skip_default_fetch
// Address: 0x106d96864; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app9git_fetch41preferred_fetch_should_skip_default_fetch() -> u64
{
  let mut v1: [i64; 2]; // stack - 0x60 | x0
  let mut v2: i64; // stack - 0x40 | x8
  let mut v3: u64; // x0 | x19
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: i64; // stack - 0x50 | x8
  let mut v6: i64; // stack - 0x38 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  loop {
    v4 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v3 = SUB168(v4,0);
    if v3 == 0 {
      /* kuna: unstructured goto to label_106d968dc */ panic!("kuna: unstructured goto to label_106d968dc");
    }
    (**((SUB168(v4,8) + 0x38) as *mut *mut *const ()))(&mut v2,v3);
    if !(v6 != 0x7fd0684534b57b4d || v2 != -0x2d566b1573606387) {
      break;
    }
  }
  v3 = (*((v3 + 0x20) as *mut u8) <= 3) as u64;
// label_106d968dc:
  if (v1[0] != 0 && (v5 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v5 << 4,8);
  }
  return v3;
}
