// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::llm_token_mint_was_denied_for_payment
// Address: 0x106e252b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment() -> u64
{
  let mut v1: [i64; 2]; // stack - 0x60 | x0
  let mut v2: i64; // stack - 0x40 | x8
  let mut v3: *mut i64; // x0 | x19
  let mut v4: i64; // x1
  let mut v5: u64; // x19
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: i64; // stack - 0x50 | x8
  let mut v8: i64; // stack - 0x38 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
  v4 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  loop {
    v5 = 0;
    if v3 == core::ptr::null_mut__ {
// label_106e25348:
      if (v1[0] != 0 && (v7 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v7 << 4,8);
      }
      return v5;
    }
    (**((v4 + 0x38) as *mut *mut *const ()))(&mut v2,v3);
    if ((v8 == 0x6c0f70be9afddd70 && v2 == 0x586bd418a9e1f0b1 && (0 <= *v3)) && (*(&mut v3[6] as *mut i16) == 0x192)) {
      v5 = 1;
      /* kuna: unstructured goto to label_106e25348 */ panic!("kuna: unstructured goto to label_106e25348");
    }
    v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v4 = SUB168(v6,8);
    v3 = SUB168(v6,0);
  }
}
