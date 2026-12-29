// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::bound_worktree_histories
// Address: 0x102f2eb44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount24bound_worktree_histories(mut a0: *mut struct_38) // return-dupe x3
{
  let mut v1: u64; // tmp
  let mut v2: i64; // stack - 0x80 | x20
  let mut v3: *mut i64; // stack - 0xa0 | x22 | x25 | x26
  let mut v4: u64; // stack - 0x98 | x23 | x8
  let mut v5: i64; // stack - 0x88 | x24
  let mut v6: *mut i64; // stack - 0x90 | x25
  let mut v7: *mut i64; // x25
  let mut v8: *mut i64; // stack - 0xa0 | x22 | x25 | x26
  let mut v9: u64; // x27
  let mut v10: i64; // d0
  let mut v11: i64; // d0 | x1
  let mut v12: u64; // stack - 0x98 | x23 | x9
  let mut v13: *mut i64; // stack - 0x90 | x25
  let mut v14: i64; // stack - 0x88 | x24 | x8
  let mut v15: i64; // stack - 0x80 | stack - 0x88 | x20 | x24
  let mut v16: i64; // stack - 0x78 | x21
  
  __RNvCs22YO9kUvf1T_14worktree_mount10load_state(&mut v3);
  v4 = v12;
  if v3 == core::ptr::null_mut__ {
    (*a0).field_0x0 = 0xffffffffffffffff;
    (*a0).field_0x8 = v12;
    return;
  }
  v2 = v15;
  v5 = v14;
  v11 = v12 + 1;
  v6 = &mut v3[1];
  v10 = *v3;
  v12 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
  v15 = v14;
  v13 = v6;
  v14 = v3 as i64 + v11;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs22YO9kUvf1T_14worktree_mount20BoundWorktreeHistoryEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterNtB13_14MountRecordKeyNtB13_19WorktreeMountRecordENCNvB13_24bound_worktree_histories0EE9from_iterB13_(a0,&mut v3);
  if v4 != 0 {
    if v5 != 0 {
      v11 = *v3;
      v9 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
      v8 = v3;
      loop {
        while v9 == 0 {
          v7 = &mut v6[1];
          v11 = *v6;
          v8 = &mut v8[-0x178];
          v9 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
          v6 = v7;
        }
        v1 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v9 = v9 - 1 & v9;
        v5 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v8[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
        if !(v5 != 0) {
          break;
        }
      }
    }
    v11 = v4 * 0x179 + 0x181;
    if v11 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v3[v4 * -0x2f + -0x2f],v11,8);
    }
  }
  if v16 == 0 {
    return;
  }
  v4 = v16 * 0x11 & 0xfffffffffffffff8;
  v11 = v4 + v16 + 0x21;
  if v11 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v2 - v4) + -0x18,v11,8);
  return;
}
