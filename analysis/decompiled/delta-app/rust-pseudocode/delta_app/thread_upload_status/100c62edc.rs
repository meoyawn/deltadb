// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_upload_status
// Address: 0x100c62edc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app20thread_upload_status(mut a0: [u8; 16], mut a1: *mut i64, mut a2: *mut u64) // ternary
{
  let mut v1: i64; // stack - 0x68 | x19
  let mut v2: u64; // stack - 0x60 | x20
  let mut v3: i64; // stack - 0x68 | x19
  let mut v4: *mut i64; // stack - 0x50 | x8
  let mut v5: u8; // stack - 0x31
  let mut v6: u64; // x8
  let mut v7: i64; // x21 | x9
  let mut v8: u64; // stack - 0x60 | x20
  let mut v9: u64; // stack - 0x58
  let mut v10: u64; // stack - 0x48
  let mut v11: u64; // stack - 0x40
  
  v7 = *a2 - 10;
  if *a2 <= 9 {
    v7 = 7;
  }
  if 4 < v7 {
    if v7 == 5 {
      v6 = a2[1];
      if v6 != 0xffffffffffffffff {
        v7 = v6 - 2;
        if v6 <= 1 {
          v7 = 3;
        }
        if 3 <= v7 { // branch-flip
          if 5 <= v7 { // branch-flip
            v6 = if v7 != 5 { 8 } else { 7 }; // branch-flip
          }
          else {
            a0._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
          }
        }
        else if v7 != 0 { // branch-flip
          a0._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
        }
        else {
          v6 = 2;
        }
      }
      *a1 = 5;
      a1[1] = v6;
      *(&mut a1[2] as *mut [u8; 16]) = a0._0_16_;
      return;
    }
    if v7 != 6 {
      v3 = 0;
      v8 = 1;
      v11 = 0x60000020;
      v4 = &mut v3;
      v9 = 0;
      v10 = 0x1095538a8;
      if __RNvXNtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB2_17ThreadUploadErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a2,&mut v4) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,&mut v5,0x1095517e8,0x1095538d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v8;
      v1 = v3;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut a1[1],v8,v9);
      if v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
        *a1 = v7;
        return;
      }
    }
  }
  *a1 = v7;
  return;
}
