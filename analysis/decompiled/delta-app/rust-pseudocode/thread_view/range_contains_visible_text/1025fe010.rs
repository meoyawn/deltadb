// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::range_contains_visible_text
// Address: 0x1025fe010; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view27range_contains_visible_text(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64) -> u64
{
  let mut v1: *mut u8; // x9
  let mut v2: u32; // w10 | w11
  let mut v3: u8; // w8
  let mut v4: u32; // w11
  let mut v5: *mut u8; // x0 | x8
  let mut v6: [u8; 440]; // stack - 0x1e8
  let mut v7: *mut u8; // x0 | x8
  let mut v8: i64; // x1
  let mut v9: [u8; 16]; // x1:x0
  
  if a3 <= a1 {
    a3 = a1;
  }
  if a2 <= a4 {
    a4 = a2;
  }
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v6,a0,a3,a4,0x1096365f8);
  v9 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v6);
  v8 = SUB168(v9,8);
  v7 = SUB168(v9,0);
  loop {
    if v7 == core::ptr::null_mut__ {
      return 0;
    }
    if v8 != 0 {
      v1 = &mut v7[v8];
      loop {
        v2 = *v7 as u32;
        v5 = &mut v7[1];
        if (*v7 as u8) < b'\0' {
          if 0xe0 <= v2 { // branch-flip
            v4 = v7[2] & 0x3f | (v7[1] & 0x3f) << 6;
            if 0xf0 <= v2 { // branch-flip
              v2 = v7[3] & 0x3f | v4 << 6 | (v2 & 7) << 0x12;
              v5 = &mut v7[4];
            }
            else {
              v2 = v4 | (v2 & 0x1f) << 0xc;
              v5 = &mut v7[3];
            }
          }
          else {
            v2 = v7[1] & 0x3f | (v2 & 0x1f) << 6;
            v5 = &mut v7[2];
          }
        }
        v7 = v5;
        if (5 <= v2 - 9 && (v2 != 0x20)) {
          if v2 <= 0x84 {
            return 1;
          }
          v4 = v2 >> 8;
          if 0x20 <= v4 { // branch-flip
            if v4 == 0x20 {
              v3 = (WHITESPACE_MAP[v2 as u64 & 0xff] as u8) >> 1;
              /* kuna: unstructured goto to label_1025fe080 */ panic!("kuna: unstructured goto to label_1025fe080");
            }
            if v4 != 0x30 {
              return 1;
            }
            if v2 != 0x3000 {
              return 1;
            }
          }
          else if v4 != 0 { // branch-flip
            if v4 != 0x16 {
              return 1;
            }
            if v2 != 0x1680 {
              return 1;
            }
          }
          else {
            v3 = WHITESPACE_MAP[v2 as u64 & 0xff] as u8;
// label_1025fe080:
            if v3 & 1 == 0 {
              return 1;
            }
          }
        }
        if !(v7 != v1) {
          break;
        }
      }
    }
    v9 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v6);
    v8 = SUB168(v9,8);
    v7 = SUB168(v9,0);
  }
}
