// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::repository_store::legacy_import::write_repository
// Address: 0x1061289c8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs3D23YHuNlAj_7deltadb16repository_store13legacy_import16write_repository(mut a0: u64, mut a1: *mut [u8; 16]) -> i64
{
  let mut v1: u64; // x22 | x8
  let mut v2: *mut i64; // stack - 0x160 | x21
  let mut v3: u64; // d0 | stack - 0x180
  let mut v4: *mut i64; // stack - 0x160 | x21 | x9
  let mut v5: [u8; 16]; // q0 | q1 | ram 0x109213990 | stack - 0xd0
  let mut v6: *mut i64; // stack - 0x160 | stack - 0x170 | x21
  let mut v7: i64; // tmp_ldxn | x0 | x1 | x20 | x8
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // q0 | stack - 0x178
  let mut v10: i64; // stack - 0x158 | stack - 0x168 | x20 | x9
  let mut v11: i64; // stack - 0x158 | x20 | x8 | x9
  let mut v12: i64; // stack - 0x110 | x1
  let mut v13: u64; // stack - 0x108
  let mut v14: i64; // stack - 0xf8 | x1
  let mut v15: u64; // stack - 0xf0
  let mut v16: [u8; 16]; // q0 | stack - 0xc0
  let mut v17: u64; // d0 | stack - 0xb0
  let mut v18: u64; // q0 | stack - 0xa8
  let mut v19: u64; // d1 | stack - 0xa0
  let mut v20: u64; // q1 | stack - 0x98
  let mut v21: u64; // d1 | stack - 0x90
  let mut v22: u64; // q1 | stack - 0x88
  let mut v23: u64; // d0 | stack - 0x80
  let mut v24: u64; // q0 | stack - 0x78
  let mut v25: u64; // d0 | stack - 0x70
  let mut v26: u64; // q0 | stack - 0x68
  let mut v27: u64; // d1 | stack - 0x60
  let mut v28: u64; // q1 | stack - 0x58
  let mut v29: u64; // d0 | stack - 0x50
  let mut v30: u64; // q0 | stack - 0x48
  
  v3 = *(a1[4] as *mut u64);
  v9 = *(&mut a1[4][8] as *mut u64);
  v7 = *(a1[8] as *mut i64);
  v5._0_16_ = dat_109213990;
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11ensure_rootNtNtNtB8_16repository_store13legacy_import19RepositoryStoreDataNvYB1e_NtNtCs8Mbv00yxnRz_4core7default7Default7defaultEB8_(&mut v4,a0,v5);
  v2 = v4;
  if v4 != core::ptr::null_mut__ { // branch-flip
    v1 = v7 + 1;
    if v7 == -1 {
      v1 = 0xffffffffffffffff;
    }
    v6 = v4;
    v10 = v11;
    v8 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtB2_17StorageRootRefMutNtNtB4_7history13StoredHistoryENCNvMsl_B2_INtB2_14StorageRootMutB1m_E10borrow_mut0EB4_(&mut v6,0x1099451d8);
    v7 = SUB168(v8,0);
    if v1 <= *((v7 + 0x20) as *mut u64) {
      v1 = *((v7 + 0x20) as *mut u64);
    }
    *((v7 + 0x20) as *mut u64) = v1;
    v25 = *(a1[6] as *mut u64);
    v26 = *(&mut a1[6][8] as *mut u64);
    v27 = *(a1[7] as *mut u64);
    v28 = *(&mut a1[7][8] as *mut u64);
    v29 = *(a1[8] as *mut u64);
    v30 = *(&mut a1[8][8] as *mut u64);
    v17 = *(a1[2] as *mut u64);
    v18 = *(&mut a1[2][8] as *mut u64);
    v19 = *(a1[3] as *mut u64);
    v20 = *(&mut a1[3][8] as *mut u64);
    v21 = *(a1[4] as *mut u64);
    v22 = *(&mut a1[4][8] as *mut u64);
    v23 = *(a1[5] as *mut u64);
    v24 = *(&mut a1[5][8] as *mut u64);
    v5._0_16_ = *a1;
    v16._0_16_ = a1[1];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBR_16repository_store16StoredRepositoryINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v4,v7,&mut v3,v5);
    if v4 != 0x2 as *mut i64 || v11 != 0 {
      if (v14 != -1 && (v14 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v14,1);
      }
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v12,1);
      }
    }
    *SUB168(v8,8) = *SUB168(v8,8) + 1;
    v7 = *v2;
    *v2 = v7 + -1;
    LORelease();
    if v7 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&mut v6);
    }
    v11 = 0;
  }
  else {
    v7 = *(&mut a1[6][8] as *mut i64);
    if v7 != -1 && v7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[7] as *mut u64),v7,1);
    }
    if *(a1[5] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[5][8] as *mut u64),*(a1[5] as *mut i64),1);
    }
  }
  return v11;
}
