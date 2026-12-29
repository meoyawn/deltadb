// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository::dag::MaterializedMetadata>::merge
// Address: 0x105c509dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB5_20MaterializedMetadata5merge(mut a0: *mut i64, mut a1: *mut ()) -> u64 // return-dupe x3
{
  let mut v1: u8; // w8
  let mut v2: u8; // w8
  let mut v3: u32; // w9
  let mut v4: u64; // x0 | x22
  let mut v5: u64; // d0 | stack - 0x80 | x10
  let mut v6: i64; // d0 | stack - 0x50 | x22
  let mut v7: [u8; 7]; // stack - 0x47
  let mut v8: i64; // d1 | x1
  let mut v9: u64; // x2 | x9
  let mut v10: i64; // q0 | stack - 0x50 | x22
  let mut v11: i64; // q1
  let mut v12: u64; // q0 | stack - 0x78 | w9
  let mut v13: u64; // d1 | stack - 0x70
  let mut v14: u64; // q1 | stack - 0x68
  let mut v15: i64; // d0 | stack - 0x60
  let mut v16: i64; // q0 | stack - 0x58
  let mut v17: u8; // stack - 0x48
  let mut v18: u8; // stack - 0x40
  let mut v19: [u8; 7]; // stack - 0x3f
  let mut v20: u8; // stack - 0x38
  let mut v21: [u8; 7]; // stack - 0x37
  
  if *((a1 as i64 + 0x38) as *mut u8) == 0x2 {
    /* kuna: unstructured goto to label_105c50a04 */ panic!("kuna: unstructured goto to label_105c50a04");
  }
  v5 = *((a1 as i64 + 0x30) as *mut u64);
  v12 = *((a1 as i64 + 0x38) as *mut u64);
  v13 = *((a1 as i64 + 0x40) as *mut u64);
  v14 = *((a1 as i64 + 0x48) as *mut u64);
  v9 = a0[6];
  v2 = *(&mut a0[7] as *mut u8);
  if v2 != 2 {
    v18 = ((*((a0 as i64 + 0x39) as *mut u64) as u64) >> 0x38) as u8;
    v7 = *((a0 as i64 + 0x39) as *mut u64) as [u8; 7];
    v19 = *((a0 as i64 + 0x41) as *mut u64) as [u8; 7];
    v21 = ((a0[9] as u64) >> 8) as [u8; 7];
    v20 = a0[9] as u8;
    if v9 != v5 { // branch-flip
      if v5 <= v9 {
        /* kuna: unstructured goto to label_105c50a04 */ panic!("kuna: unstructured goto to label_105c50a04");
      }
    }
    else {
      v3 = v2 as u32 - (v12 as u8) as u32;
      if v3 & 0xff != 0 { // branch-flip
        if v3 >> 7 & 1 == 0 {
// label_105c50a04:
          v4 = 0;
          v1 = *((a1 as i64 + 0x58) as *mut u8);
          /* kuna: unstructured goto to label_105c50a88 */ panic!("kuna: unstructured goto to label_105c50a88");
        }
      }
      else {
        v9 = 0x10;
        if v2 & 1 == 0 {
          v9 = 0x14;
        }
        v2 = 0;
        if memcmp(&mut v7,(&mut v5 as u64 | 9) as *mut (),v9) <= -1 {
          v2 = 0xff;
        }
        if !((v2 & 1) as bool) {
          /* kuna: unstructured goto to label_105c50a04 */ panic!("kuna: unstructured goto to label_105c50a04");
        }
      }
    }
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
  if *a0 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[1],*a0,1);
  }
  *a0 = v6;
  a0[1] = CONCAT71(v7,v17);
  a0[2] = CONCAT71(v19,v18);
  v10 = *((a1 as i64 + 0x38) as *mut i64);
  v8 = *((a1 as i64 + 0x40) as *mut i64);
  v11 = *((a1 as i64 + 0x48) as *mut i64);
  a0[6] = *((a1 as i64 + 0x30) as *mut u64);
  a0[7] = v10;
  a0[8] = v8;
  a0[9] = v11;
  v4 = 1;
  v1 = *((a1 as i64 + 0x58) as *mut u8);
// label_105c50a88:
  if v1 == 0x2 {
    return v4;
  }
  v5 = *((a1 as i64 + 0x50) as *mut u64);
  v12 = *((a1 as i64 + 0x58) as *mut u64);
  v13 = *((a1 as i64 + 0x60) as *mut u64);
  v14 = *((a1 as i64 + 0x68) as *mut u64);
  v9 = a0[10];
  v2 = *(&mut a0[0xb] as *mut u8);
  if v2 != 2 {
    v18 = ((*((a0 as i64 + 0x59) as *mut u64) as u64) >> 0x38) as u8;
    v7 = *((a0 as i64 + 0x59) as *mut u64) as [u8; 7];
    v19 = *((a0 as i64 + 0x61) as *mut u64) as [u8; 7];
    v21 = ((a0[0xd] as u64) >> 8) as [u8; 7];
    v20 = a0[0xd] as u8;
    if v9 != v5 { // branch-flip
      if v5 <= v9 {
        return v4;
      }
    }
    else {
      v3 = v2 as u32 - (v12 as u8) as u32;
      if v3 & 0xff != 0 { // branch-flip
        if v3 >> 7 & 1 == 0 {
          return v4;
        }
      }
      else {
        v9 = 0x10;
        if v2 & 1 == 0 {
          v9 = 0x14;
        }
        v2 = 0;
        if memcmp(&mut v7,(&mut v5 as u64 | 9) as *mut (),v9) <= -1 {
          v2 = 0xff;
        }
        if !((v2 & 1) as bool) {
          return v4;
        }
      }
    }
  }
  if *((a1 as i64 + 0x18) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,(a1 as i64 + 0x18) as *mut i64);
    v15 = CONCAT71(v7,v17);
    v16 = CONCAT71(v19,v18);
    v8 = a0[3];
    v10 = v6;
  }
  else {
    v8 = a0[3];
    v10 = -1;
  }
  if (v8 != -1 && (v8 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[4],v8,1);
  }
  a0[3] = v10;
  a0[4] = v15;
  a0[5] = v16;
  v10 = *((a1 as i64 + 0x58) as *mut i64);
  v8 = *((a1 as i64 + 0x60) as *mut i64);
  v11 = *((a1 as i64 + 0x68) as *mut i64);
  a0[10] = *((a1 as i64 + 0x50) as *mut u64);
  a0[0xb] = v10;
  a0[0xc] = v8;
  a0[0xd] = v11;
  return 1;
}
