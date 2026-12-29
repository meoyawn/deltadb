// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::legacy_import::write
// Address: 0x102f9d928; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import5write(mut a0: u64, mut a1: *mut [u8; 16]) -> u64 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: *mut i64; // stack - 0xa0 | stack - 0xb0 | x21 | x8
  let mut v3: *mut i64; // stack - 0xa0 | x21
  let mut v4: [u8; 16]; // d0 | q0 | ram 0x107e6d338 | stack - 0x90
  let mut v5: i64; // tmp_ldxn | x1 | x22 | x8
  let mut v6: u64; // x0
  let mut v7: i64; // tmp_ldxn | x1 | x19 | x21 | x8 | x9
  let mut v8: *mut i64; // x20 | x23 | x24
  let mut v9: *mut i64; // x23 | x24
  let mut v10: *mut i64; // x24
  let mut v11: *mut i64; // x24
  let mut v12: u64; // x26 | x8
  let mut v13: i64; // d0
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: u64; // stack - 0x98 | stack - 0xa8 | x20
  let mut v16: u64; // stack - 0x98 | x20
  let mut v17: i64; // d1 | stack - 0x80
  let mut v18: i64; // q1 | stack - 0x78
  let mut v19: [u8; 16]; // q0 | stack - 0x70
  let mut v20: [u8; 16]; // q1 | stack - 0x60
  
  v4._0_16_ = dat_107e6d338;
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11ensure_rootNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateNvYB1e_NtNtCs8Mbv00yxnRz_4core7default7Default7defaultEB1i_(&mut v3,a0,v4);
  if v3 == core::ptr::null_mut__ {
    v7 = *(&mut (*a1)[8] as *mut i64);
    if v7 != 0 {
      v5 = *(&mut a1[1][8] as *mut i64);
      if v5 != 0 {
        v8 = *(*a1 as *mut *mut i64);
        v9 = &mut v8[1];
        v13 = *v8;
        v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
        loop {
          while v12 == 0 {
            v10 = &mut v9[1];
            v13 = *v9;
            v8 = &mut v8[-0x178];
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
            v9 = v10;
          }
          v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v12 = v12 - 1 & v12;
          v5 -= 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v8[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
          if !(v5 != 0) {
            break;
          }
        }
      }
      v5 = v7 * 0x179 + 0x181;
      if v5 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*a1 as *mut i64) + v7 * -0x178 + -0x178,v5,8);
      }
    }
    v7 = *(&mut a1[2][8] as *mut i64);
    if v7 != 0 {
      v12 = v7 * 0x11 & 0xfffffffffffffff8;
      v7 = v12 + v7 + 0x21;
      if v7 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*(a1[2] as *mut i64) - v12) + -0x18,v7,8);
      }
    }
    return v16;
  }
  v2 = v3;
  v15 = v16;
  v4._0_16_ = *a1;
  v17 = *(a1[1] as *mut i64);
  v18 = *(&mut a1[1][8] as *mut i64);
  v19._0_16_ = a1[2];
  v20._0_16_ = a1[3];
  v7 = *(__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0) as *mut i64);
  if v7 != 0 {
    if *((v7 + 0x68) as *mut i64) == 0 {
      *((v7 + 0x68) as *mut u64) = 0xffffffffffffffff;
      v5 = *v3;
      *v3 = v5 + 1;
      if 0 <= v5 {
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(v7 + 0x70,v3);
        *((v7 + 0x68) as *mut i64) = *((v7 + 0x68) as *mut i64) + 1;
        v14 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle10borrow_mut(&mut v2,v7);
        v8 = *SUB168(v14,0) as *mut i64;
        v7 = v8[1];
        if v7 != 0 {
          v5 = v8[3];
          if v5 != 0 {
            v9 = *v8 as *mut i64;
            v10 = &mut v9[1];
            v13 = *v9;
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
            loop {
              while v12 == 0 {
                v11 = &mut v10[1];
                v13 = *v10;
                v9 = &mut v9[-0x178];
                v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
                v10 = v11;
              }
              v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
              v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
              v12 = v12 - 1 & v12;
              v5 -= 1;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v9[-(((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
              if !(v5 != 0) {
                break;
              }
            }
          }
          v5 = v7 * 0x179 + 0x181;
          if v5 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v8 + v7 * -0x178 + -0x178,v5,8);
          }
        }
        v7 = v8[5];
        if v7 != 0 {
          v12 = v7 * 0x11 & 0xfffffffffffffff8;
          v7 = v12 + v7 + 0x21;
          if v7 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v8[4] - v12) + -0x18,v7,8);
          }
        }
        *v8 = v4._0_8_;
        v8[1] = v4._8_8_;
        v8[2] = v17;
        v8[3] = v18;
        *(&mut v8[4] as *mut [u8; 16]) = v19._0_16_;
        *(&mut v8[6] as *mut [u8; 16]) = v20._0_16_;
        *SUB168(v14,8) = *SUB168(v14,8) + 1;
        v7 = *v2;
        *v2 = v7 + -1;
        LORelease();
        if v7 != 1 {
          return 0;
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v2);
        return 0;
      }
      v6 = (*(SoftwareBreakpoint(1,0x102f9dc04) as *mut *const ()))(); // jump-as-call, return-dupe
      return v6;
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(s_109683268);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_Called_outside_a_transaction_,0x1c,s_109682900);
  v6 = (*(SoftwareBreakpoint(1,0x102f9dc04) as *mut *const ()))();
  return v6;
}
