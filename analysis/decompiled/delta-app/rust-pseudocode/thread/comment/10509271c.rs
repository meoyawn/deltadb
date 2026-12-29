// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::comment::escape_comment_text
// Address: 0x10509271c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread7comment19escape_comment_text(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // stack - 0x60 | x1
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: u64; // stack - 0x58 | x20
  let mut v4: u64; // stack - 0x50 | x2
  let mut v5: u64; // stack - 0x40 | x19
  let mut v6: u64; // stack - 0x38 | x2
  
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(&mut v2,a1,a2,0x26,0x1090e8d2b,5);
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(&mut v1,v5,v6,0x3c,0x1090e8d30,4);
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(a0,v3,v4,0x3e,0x1090e8d34,4);
  if v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v1,1);
  }
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1); // tail-call
    return;
  }
  return;
}
