// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::agent_response_range_at_offset
// Address: 0x1025ffa90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view30agent_response_range_at_offset(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: u32; // stack - 0x32b8 | w8
  let mut v2: [u8; 1104]; // stack - 0x3758
  let mut v3: [u32; 2]; // stack - 0x32d0 | w8
  let mut v4: i64; // stack - 0x3308 | x26
  let mut v5: [u8; 128]; // stack - 0x32a0
  let mut v6: [i64; 56]; // stack - 0x3220
  let mut v7: [u64; 491]; // stack - 0x2fb8
  let mut v8: i64; // x19 | x27
  let mut v9: i64; // stack - 0x3300 | x25
  let mut v10: u64; // stack - 0x32f8 | stack - 0x3760 | x1 | x9
  let mut v11: u64; // stack - 0x32f0 | stack - 0x3768 | x2 | x8
  let mut v12: u64; // stack - 0x32e8 | x23
  let mut v13: u64; // stack - 0x32e0 | x24
  let mut v14: u64; // stack - 0x32c8 | x8
  let mut v15: u64; // stack - 0x32c0 | x9
  let mut v16: u32; // stack - 0x32b8 | w8
  let mut v17: u64; // stack - 0x3060
  let mut v18: u64; // stack - 0x2060
  let mut v19: u64; // stack - 0x1060
  let mut v20: u64; // stack - 0xb0 | x8
  let mut v21: i64; // stack - 0xa8 | x8
  let mut v22: u64; // stack - 0xa0
  let mut v23: u64; // stack - 0x98
  let mut v24: u64; // stack - 0x90
  
  v19 = 0;
  v18 = 0;
  v17 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v2,a1);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(v3,v2,a2);
  __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&mut v4,v3);
  v1 = v16;
  if v4 != -1 { // branch-flip
    if v16 != 0 {
      v8 = 0;
      v16 = 0;
      loop {
        if v5[v8] != 0xff {
          (**((*((v6 as i64 + v8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v6 as i64 + v8 + 0x18) as *mut u64),*((v6 as i64 + v8 + 8) as *mut u64),*((v6 as i64 + v8 + 0x10) as *mut u64));
        }
        if *((v7 as i64 + v8) as *mut u64) != 0xffffffffffffffff && 2 <= *((v7 as i64 + v8) as *mut u64) {
          (**((*((v7 as i64 + v8 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v7 as i64 + v8 + 0x20) as *mut u64),*((v7 as i64 + v8 + 0x10) as *mut u64),*((v7 as i64 + v8 + 0x18) as *mut u64));
        }
        v8 += 800;
        if !(v1 as u64 * 800 - v8 != 0) {
          break;
        }
      }
    }
    if v20 != 0xffffffffffffffff && 1 < v20 {
      (**((v21 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
    }
    if v4 != 1 { // branch-flip
      *a0 = 0;
      if v4 != 0 {
        (**((v9 + 0x20) as *mut *mut *const ()))(v12,v10,v11);
      }
    }
    else {
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v3,v2,v13);
      if (v3[0] & 1 != 0 && ((v15 == a2 || (v14 <= a2 && a2 < v15)))) {
        a0[1] = v14;
        a0[2] = v15;
        *a0 = 1;
      }
      else {
        *a0 = 0;
      }
    }
  }
  else {
    *a0 = 0;
    if v16 != 0 {
      v8 = 0;
      v16 = 0;
      loop {
        if v5[v8] != 0xff {
          (**((*((v6 as i64 + v8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v6 as i64 + v8 + 0x18) as *mut u64),*((v6 as i64 + v8 + 8) as *mut u64),*((v6 as i64 + v8 + 0x10) as *mut u64));
        }
        if *((v7 as i64 + v8) as *mut u64) != 0xffffffffffffffff && 2 <= *((v7 as i64 + v8) as *mut u64) {
          (**((*((v7 as i64 + v8 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v7 as i64 + v8 + 0x20) as *mut u64),*((v7 as i64 + v8 + 0x10) as *mut u64),*((v7 as i64 + v8 + 0x18) as *mut u64));
        }
        v8 += 800;
        if !(v1 as u64 * 800 - v8 != 0) {
          break;
        }
      }
    }
    if v20 != 0xffffffffffffffff && 2 <= v20 {
      (**((v21 + 0x20) as *mut *mut *const ()))(v24,v22,v23);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v2);
  return;
}
