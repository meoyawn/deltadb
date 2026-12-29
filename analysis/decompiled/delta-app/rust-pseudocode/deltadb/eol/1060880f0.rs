// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::eol::tracked_crlf_text_has_crlf::<deltadb::rope::RopeSliceBytes<delta_collections::allocator::ArcAllocator>>
// Address: 0x1060880f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs3D23YHuNlAj_7deltadb3eol26tracked_crlf_text_has_crlfINtNtB4_4rope14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEB4_(mut a0: *mut ()) -> bool // early-return x2
{
  let mut v1: [u8; 448]; // stack - 0x220
  let mut v2: *mut u8; // x0
  let mut v3: *mut u8; // x0
  let mut v4: i64; // x1
  let mut v5: i64; // x19
  let mut v6: i64; // x20
  let mut v7: u64; // x21
  let mut v8: u64; // x22
  let mut v9: i64; // x23
  let mut v10: u8; // w24
  let mut v11: bool; // w27
  let mut v12: u32; // w28
  let mut v13: [u8; 16]; // x1:x0
  
  memcpy(v1,a0,0x1b8);
  v13 = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v1);
  v4 = SUB168(v13,8);
  v3 = SUB168(v13,0);
  if v3 == core::ptr::null_mut__ {
    return 0;
  }
  v11 = 0;
  v10 = 0;
  v12 = 0;
  v5 = 0;
  v7 = 0;
  v9 = 0;
  v8 = 0;
  v6 = 0;
  loop {
    if v4 != 0 {
      loop {
        v2 = &mut v3[1];
        v10 = *v3;
        if v11 {
          if v10 != 10 {
            v5 += 1;
            /* kuna: unstructured goto to label_106088194 */ panic!("kuna: unstructured goto to label_106088194");
          }
          v11 = 0;
        }
        else {
// label_106088194:
          if v10 != 10 { // branch-flip
            if v10 != 0xd { // branch-flip
              if v10 != 0x7f {
                if 0x20 <= v10 {
// label_1060881e8:
                  v11 = 0;
                  v8 += 1;
                  /* kuna: unstructured goto to label_106088178 */ panic!("kuna: unstructured goto to label_106088178");
                }
                if v10 <= 0x1b {
                  if 1 << ((v10 & 0x1f) as u64) & 0x8003700 != 0 {
                    /* kuna: unstructured goto to label_1060881e8 */ panic!("kuna: unstructured goto to label_1060881e8");
                  }
                  if v10 == 0 {
                    v11 = 0;
                    v6 += 1;
                    v7 += 1;
                    /* kuna: unstructured goto to label_106088178 */ panic!("kuna: unstructured goto to label_106088178");
                  }
                }
              }
              v11 = 0;
              v7 += 1;
            }
            else {
              v11 = 1;
            }
          }
          else {
            v11 = 0;
            v9 += 1;
          }
        }
// label_106088178:
        v4 -= 1;
        v3 = v2;
        if !(v4 != 0) {
          break;
        }
      }
      v12 = 1;
    }
    v13 = __RNvXsg_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_14RopeSliceBytesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextB7_(v1);
    v4 = SUB168(v13,8);
    v3 = SUB168(v13,0);
    if v3 == core::ptr::null_mut__ {
      if v9 != 0 {
        return (v5 == -(v11 as u64) && v6 == 0) && v7 - (v12 & (v10 == 0x1a)) as u64 <= v8 >> 7;
      }
      return 0;
    }
  }
}
