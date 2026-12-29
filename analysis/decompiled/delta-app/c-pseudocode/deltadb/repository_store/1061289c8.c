// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::repository_store::legacy_import::write_repository
// Address: 0x1061289c8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtNtCs3D23YHuNlAj_7deltadb16repository_store13legacy_import16write_repository(unsigned long a0,char (*a1)[16])
{
  unsigned long v1; // x22 | x8
  long *v2; // stack - 0x160 | x21
  unsigned long v3; // d0 | stack - 0x180
  long *v4; // stack - 0x160 | x21 | x9
  char v5 [16]; // q0 | q1 | ram 0x109213990 | stack - 0xd0
  long *v6; // stack - 0x160 | stack - 0x170 | x21
  long v7; // tmp_ldxn | x0 | x1 | x20 | x8
  unsigned __int128 v8; // x1:x0
  unsigned long v9; // q0 | stack - 0x178
  long v10; // stack - 0x158 | stack - 0x168 | x20 | x9
  long v11; // stack - 0x158 | x20 | x8 | x9
  long v12; // stack - 0x110 | x1
  unsigned long v13; // stack - 0x108
  long v14; // stack - 0xf8 | x1
  unsigned long v15; // stack - 0xf0
  char v16 [16]; // q0 | stack - 0xc0
  unsigned long v17; // d0 | stack - 0xb0
  unsigned long v18; // q0 | stack - 0xa8
  unsigned long v19; // d1 | stack - 0xa0
  unsigned long v20; // q1 | stack - 0x98
  unsigned long v21; // d1 | stack - 0x90
  unsigned long v22; // q1 | stack - 0x88
  unsigned long v23; // d0 | stack - 0x80
  unsigned long v24; // q0 | stack - 0x78
  unsigned long v25; // d0 | stack - 0x70
  unsigned long v26; // q0 | stack - 0x68
  unsigned long v27; // d1 | stack - 0x60
  unsigned long v28; // q1 | stack - 0x58
  unsigned long v29; // d0 | stack - 0x50
  unsigned long v30; // q0 | stack - 0x48
  
  v3 = *(unsigned long *)a1[4];
  v9 = *(unsigned long *)&a1[4][8];
  v7 = *(long *)a1[8];
  memcpy(&v5,&dat_109213990,0x10);
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11ensure_rootNtNtNtB8_16repository_store13legacy_import19RepositoryStoreDataNvYB1e_NtNtCs8Mbv00yxnRz_4core7default7Default7defaultEB8_(&v4,a0,v5);
  v2 = v4;
  if (v4) { // branch-flip
    v1 = v7 + 1;
    if (v7 == -1)
      v1 = 0xffffffffffffffff;
    v6 = v4;
    v10 = v11;
    v8 = __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtB2_17StorageRootRefMutNtNtB4_7history13StoredHistoryENCNvMsl_B2_INtB2_14StorageRootMutB1m_E10borrow_mut0EB4_(&v6,0x1099451d8);
    v7 = SUB168(v8,0);
    if (v1 <= *(unsigned long *)(v7 + 0x20))
      v1 = *(unsigned long *)(v7 + 0x20);
    *(unsigned long *)(v7 + 0x20) = v1;
    v25 = *(unsigned long *)a1[6];
    v26 = *(unsigned long *)&a1[6][8];
    v27 = *(unsigned long *)a1[7];
    v28 = *(unsigned long *)&a1[7][8];
    v29 = *(unsigned long *)a1[8];
    v30 = *(unsigned long *)&a1[8][8];
    v17 = *(unsigned long *)a1[2];
    v18 = *(unsigned long *)&a1[2][8];
    v19 = *(unsigned long *)a1[3];
    v20 = *(unsigned long *)&a1[3][8];
    v21 = *(unsigned long *)a1[4];
    v22 = *(unsigned long *)&a1[4][8];
    v23 = *(unsigned long *)a1[5];
    v24 = *(unsigned long *)&a1[5][8];
    *(unsigned __int128 *)v5 = *a1;
    *(unsigned __int128 *)v16 = a1[1];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtBR_16repository_store16StoredRepositoryINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v4,v7,&v3,v5);
    if (v4 != (long *)0x2 || v11) {
      if ((v14 != -1) && (v14))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v14,1);
      if (v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v12,1);
    }
    *SUB168(v8,8) = *SUB168(v8,8) + 1;
    v7 = *v2;
    *v2 = v7 + -1;
    LORelease();
    if (v7 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v6);
    }
    v11 = 0;
  }
  else {
    v7 = *(long *)&a1[6][8];
    if (v7 != -1 && v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[7],v7,1);
    if (*(long *)a1[5])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[5][8],*(long *)a1[5],1);
  }
  return v11;
}
