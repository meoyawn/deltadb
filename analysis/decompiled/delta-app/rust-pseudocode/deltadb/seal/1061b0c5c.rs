// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::seal::SealedInterval<deltadb::delta::DeltaId>>::resolve_visible_range::<delta_collections::allocator::ArcAllocator>
// Address: 0x1061b0c5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_NtCs3D23YHuNlAj_7deltadb4sealINtB6_14SealedIntervalNtNtB8_5delta7DeltaIdE21resolve_visible_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEB8_(mut a0: *mut u64, mut a1: *mut u8, mut a2: *mut i64)
{
  let mut v1: *mut u64; // x10 | x9
  let mut v2: u32; // w10 | w11
  let mut v3: u8; // w22 | w23 | w24
  let mut v4: [u64; 24]; // stack - 0x118
  let mut v5: u32; // w8 | w9
  let mut v6: u64; // x8
  let mut v7: u64; // x8
  let mut v8: *mut u64; // x10 | x9
  let mut v9: *mut u64; // x10 | x9
  let mut v10: u64; // x22
  let mut v11: [u8; 12]; // w1:x0
  let mut v12: u64; // stack - 0x58 | x8
  
  v3 = *a1;
  v10 = v3 as u64;
  if v3 != 0 { // branch-flip
    if v3 != 1 { // branch-flip
      v2 = *((*a2 + 0x20) as *mut u32);
      if v2 == 0 {
        v10 = 0;
        v6 = a1[0x38] as u64;
        if a1[0x38] != 0 {
          /* kuna: unstructured goto to label_1061b0d38 */ panic!("kuna: unstructured goto to label_1061b0d38");
        }
        v6 = 0;
        /* kuna: unstructured goto to label_1061b0df4 */ panic!("kuna: unstructured goto to label_1061b0df4");
      }
      v5 = 0;
      v10 = 0;
      v1 = (*a2 + 0x28) as *mut u64;
      v8 = v1;
      loop {
        v9 = &mut v8[2];
        v5 |= *v8 as u32;
        v10 = v8[1] + v10;
        v8 = v9;
        if !(v9 != &mut v1[v2 as u64 * 2]) {
          break;
        }
      }
      if v5 & 1 == 0 {
        /* kuna: unstructured goto to label_1061b0d30 */ panic!("kuna: unstructured goto to label_1061b0d30");
      }
    }
    else {
      v3 = a1[1];
      v12 = 0;
      v11 = __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE42offset_and_visibility_for_fragment_id_implKb0_KB39_EB8_(a2,&mut a1[8],1,v4);
      if 5 <= v12 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v12 * 0x30,8);
      }
      if SUB124(v11,8) & 0xff != 2 {
        v10 = SUB128(v11,0) + ((v3 == 0) as u32 & SUB124(v11,8)) as u64;
        /* kuna: unstructured goto to label_1061b0d30 */ panic!("kuna: unstructured goto to label_1061b0d30");
      }
    }
// label_1061b0dd8:
    v7 = 0;
  }
  else {
// label_1061b0d30:
    v6 = a1[0x38] as u64;
    if a1[0x38] != 0 {
// label_1061b0d38:
      if v6 as i32 != 1 { // branch-flip
        v2 = *((*a2 + 0x20) as *mut u32);
        if v2 != 0 { // branch-flip
          v5 = 0;
          v6 = 0;
          v1 = (*a2 + 0x28) as *mut u64;
          v8 = v1;
          loop {
            v9 = &mut v8[2];
            v5 |= *v8 as u32;
            v6 = v8[1] + v6;
            v8 = v9;
            if !(v9 != &mut v1[v2 as u64 * 2]) {
              break;
            }
          }
          if v5 & 1 != 0 {
            /* kuna: unstructured goto to label_1061b0dd8 */ panic!("kuna: unstructured goto to label_1061b0dd8");
          }
        }
        else {
          v6 = 0;
        }
      }
      else {
        v3 = a1[0x39];
        v12 = 0;
        v11 = __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE42offset_and_visibility_for_fragment_id_implKb0_KB39_EB8_(a2,&mut a1[0x40],1,v4);
        if 5 <= v12 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v12 * 0x30,8);
        }
        if SUB124(v11,8) & 0xff == 2 {
          /* kuna: unstructured goto to label_1061b0dd8 */ panic!("kuna: unstructured goto to label_1061b0dd8");
        }
        v6 = SUB128(v11,0) + ((v3 == 0) as u32 & SUB124(v11,8)) as u64;
      }
    }
// label_1061b0df4:
    a0[1] = v10;
    a0[2] = v6;
    v7 = 1;
  }
  *a0 = v7;
  return;
}
