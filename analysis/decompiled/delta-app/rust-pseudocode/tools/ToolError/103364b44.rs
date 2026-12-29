// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ToolError>::message::<&str>
// Address: 0x103364b44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs_CsjRfj4QlNGuc_5toolsNtB5_9ToolError7messageReEB5_(mut a0: u64, mut a1: *mut (), mut a2: u64) -> [u8; 16]
{
  let mut v1: u64; // stack - 0x48 | stack - 0x58 | x19 | x2
  let mut v2: [u8; 16]; // x1:x0 | x20
  let mut v3: u64; // x23
  let mut v4: *mut (); // stack - 0x50 | x0 | x21
  let mut v5: u64; // stack - 0x48 | stack - 0x58 | x19 | x2
  
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_103364b74 */ panic!("kuna: unstructured goto to label_103364b74");
  }
  v3 = 0;
  loop {
    v2._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a1 = SUB168(v2._0_16_,8);
    a0 = SUB168(v2._0_16_,0);
// label_103364b74:
    if a2 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v4 != core::ptr::null_mut__ {
      memcpy(v4,a1,a2);
      v1 = a2; // return-dupe
      v5 = a2;
      v2._0_8_ = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&mut v1);
      v2._8_8_ = a0;
      return v2._0_16_;
    }
  }
  v4 = 0x1 as *mut ();
  v1 = a2;
  v5 = a2;
  v2._0_8_ = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&mut v1);
  v2._8_8_ = a0;
  return v2._0_16_;
}
