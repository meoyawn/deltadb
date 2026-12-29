// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::image_ingest::ensure_image_input_byte_count
// Address: 0x105196104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread12image_ingest29ensure_image_input_byte_count(mut a0: u64) -> u64
{
  let mut v1: u64; // stack - 0x38 | x0
  let mut v2: *mut u64; // stack - 0x30 | x8
  let mut v3: *mut *const (); // stack - 0x28
  let mut v4: u64; // stack - 0x20
  let mut v5: *mut *const (); // stack - 0x18
  
  if a0 <= 0x1400000 {
    return 0;
  }
  v2 = &mut v1;
  v3 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v4 = 0x1090eebc8;
  v5 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v1 = a0;
  return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109405c7b,&mut v2);
}
