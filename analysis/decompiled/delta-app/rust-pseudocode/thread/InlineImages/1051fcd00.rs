// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::InlineImages>::at
// Address: 0x1051fcd00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsd3o7nXBhynO_6threadNtB2_12InlineImages2at(mut a0: i64, mut a1: u64, mut a2: *mut (), mut a3: u64) -> *mut i64
{
  let mut v1: [u8; 24]; // stack - 0xba0
  let mut v2: u64; // stack - 0xba8 | x1
  let mut v3: [u64; 333]; // stack - 0xae8
  let mut v4: [u64; 20]; // stack - 0xb88 | w19 | w8
  let mut v5: *mut i64; // x8
  let mut v6: i64; // x8
  let mut v7: u64; // x19 | x9
  let mut v8: *mut u64; // x20
  let mut v9: *mut i64; // x21
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: u64; // stack - 0x80
  let mut v12: u64; // stack - 0x78 | x8
  let mut v13: *mut u64; // stack - 0x70 | x8
  let mut v14: u8; // stack - 0x68
  
  v2 = a1;
  __RNvMsJ_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_18OrderedMapSnapshotNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread11InlineImageE19entries_from_offsetB1I_(v1,a0 + 0x198,a1,a0);
  v14 = 0;
  v13 = &mut v2;
  loop {
    loop {
      if v4[0] as u32 == 0 {
        return 0 as *mut i64;
      }
      v5 = *((v4 as i64 + ((v4[0] as u32) as u64 * 0x16 + -1) * 2 * 4) as *mut *mut i64);
      if *v5 != 1 {
        v9 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_1051fce60 */ panic!("kuna: unstructured goto to label_1051fce60");
      }
      v7 = *((v4 as i64 + (v4[0] as u32) as u64 * 0x2c * 4) as *mut u64);
      if *(&mut v5[0x2a3] as *mut u32) <= v7 {
        v9 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_1051fce60 */ panic!("kuna: unstructured goto to label_1051fce60");
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread11InlineImageEINtB16_12LastEntryKeyB1Y_ENtNtB7_9allocator11RcAllocatorE4nextB2B_(v1);
      v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v11,&mut v5[v7 * 0x1f + 0x2ab]);
      if !(SUB168(v10,0) != 1 || SUB168(v10,8) < v12) {
        break;
      }
    }
    if SUB168(v10,8) != *v13 {
      v9 = core::ptr::null_mut__;
      v14 = 1;
      break;
    }
    v9 = &mut v5[v7 * 0x1f + 0x2a4];
    if !((v5[v7 * 0x1f + 0x2aa] != a3 || (v6 = v5[v7 * 0x1f + 0x2a9], memcmp((v6 + 0x10) as *mut (),a2,a3) != 0))) {
      break;
    }
  }
// label_1051fce60:
  if v4[0] as u32 != 0 {
    v7 = (v4[0] as u32) as u64;
    v8 = v3;
    loop {
      if *(&mut v8[-0x13] as *mut u8) != 0xff {
        (**((v8[-3] + 0x20) as *mut *mut *const ()))(*v8,v8[-2],v8[-1]);
      }
      v8 = &mut v8[0x16];
      v7 -= 1;
      if !(v7 != 0) {
        break;
      }
    }
  }
  return v9;
}
