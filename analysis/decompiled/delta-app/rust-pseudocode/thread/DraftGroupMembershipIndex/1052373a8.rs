// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::DraftGroupMembershipIndex>::remove_reverse_membership
// Address: 0x1052373a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsu_Csd3o7nXBhynO_6threadNtB5_25DraftGroupMembershipIndex25remove_reverse_membership(mut a0: *mut (), mut a1: u64, mut a2: u64) // return-dupe x3
{
  let mut v1: *mut i64; // x11
  let mut v2: u64; // x10
  let mut v3: u64; // x11 | x12
  let mut v4: *mut i64; // stack - 0x38 | x21 | x8
  let mut v5: *mut i64; // stack - 0x50 | x8
  let mut v6: *mut i64; // stack - 0x48 | x0 | x8
  let mut v7: i64; // tmp_ldxn | x22 | x8
  let mut v8: *mut u64; // x0
  let mut v9: *mut *mut i64; // sp | x0
  let mut v10: *mut i64; // stack - 0x38 | x8
  let mut v11: *mut u64; // x20
  let mut v12: *mut i64; // stack - 0x40 | x0 | x9
  let mut v13: *mut i64; // stack - 0x38 | x21 | x8
  
  v9 = &mut v5;
  v11 = (a0 as i64 + 8) as *mut u64;
  v8 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBU_B1b_uNtNtB8_9allocator12ArcAllocatorEB2d_E3getB1b_ECsd3o7nXBhynO_6thread(*v11,a2) as *mut u64;
  if v8 != core::ptr::null_mut__ { // branch-flip
    v7 = *(*v8 as *mut i64);
    *(*v8 as *mut i64) = v7 + 1;
    if v7 < 0 {
      (*(SoftwareBreakpoint(1,0x1052375e8) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v5 = *v8 as *mut i64;
    if __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtB7_9allocator12ArcAllocatorE6removeCsd3o7nXBhynO_6thread(&mut v5,a1) & 1 == 0 {
      /* kuna: unstructured goto to label_1052375c0 */ panic!("kuna: unstructured goto to label_1052375c0");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v12 != core::ptr::null_mut__ {
      *v12 = &mut v5[2] as i64;
      v12[1] = 0;
      v10 = 0x1 as *mut i64;
      v6 = 0x1 as *mut i64;
      v13 = 0x1 as *mut i64;
      loop {
        v4 = v13;
        v1 = v12[v10 as i64 * 2 + -2] as *mut i64;
        v2 = v12[v10 as i64 * 2 + -1];
        if *v1 != 0 { // branch-flip
          if *v1 != 1 { // branch-flip
            v3 = v1[3];
          }
          else {
            v3 = v1[2];
            if (v1[0x45] as u64) <= 4 {
              v3 = v1[0x45];
            }
          }
          if v2 < v3 {
            v12[v10 as i64 * 2 + -1] = v2 + 1;
            if v6 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,(v6 as i64) << 4,8);
            }
            v6 = __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBT_B1a_uNtNtB7_9allocator12ArcAllocatorEB2c_E6insertCsd3o7nXBhynO_6thread(v11,a2,v5) as *mut i64;
            if v6 == core::ptr::null_mut__ {
              return;
            }
            v7 = *v6;
            *v6 = v7 + -1;
            LORelease();
            if v7 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            v9 = &mut v6;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v9); // return-dupe
            return;
          }
// label_1052374cc:
          v10 = (v10 as i64 + -1) as *mut i64;
        }
        else {
          if *(&mut v1[1] as *mut u32) <= v2 {
            /* kuna: unstructured goto to label_1052374cc */ panic!("kuna: unstructured goto to label_1052374cc");
          }
          v12[v10 as i64 * 2 + -1] = v2 + 1;
          v7 = v1[v2 + 2];
          if v13 == v6 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArceEE8grow_oneCsd3o7nXBhynO_6thread(&mut v6);
          }
          v12[v4 as i64 * 2] = v7 + 0x10;
          (&mut v12[v4 as i64 * 2])[1] = 0;
          v10 = (v4 as i64 + 1) as *mut i64;
        }
        v13 = v10;
        if v10 == core::ptr::null_mut__ {
          if v6 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,(v6 as i64) << 4,8);
          }
          v6 = __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorIBT_B1a_uNtNtB7_9allocator12ArcAllocatorEB2c_E6removeCsd3o7nXBhynO_6thread(v11,a2) as *mut i64;
          if v6 != core::ptr::null_mut__ {
            v7 = *v6;
            *v6 = v7 + -1;
            LORelease();
            if v7 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v6);
            }
          }
          v7 = *v5;
          *v5 = v7 + -1;
          LORelease();
          if v7 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v9);
          return;
        }
      }
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_forward_draft_membership_must_have_a_reverse_bucketforward_draft_membership_must_have_a_reverse_member_,0x33,0x1098adbe8);
// label_1052375c0:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_forward_draft_membership_must_have_a_reverse_member_,0x33,0x1098adc00);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x1052375e8) as *mut *const ()))();
  return;
}
