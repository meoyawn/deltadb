// Generated c pseudocode; not original source.
// Address: 0x10090e700; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXs6_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(long *a0,long *a1)
{
  unsigned int v1; // stack - 0x170 | w23
  unsigned int v2; // w22
  unsigned int v3; // w11
  unsigned int v4 [2]; // stack - 0x170 | w23
  unsigned long v5 [33]; // stack - 0x168
  long v6; // tmp_ldxn | x0 | x8
  unsigned int *v7; // x8
  unsigned int *v8; // x8
  long v9; // x23 | x9
  unsigned long v10; // x10
  long *v11; // x20
  long v12; // x20
  long v13; // x21
  long v14; // x23 | x24 | x9
  unsigned long *v15; // x24
  unsigned long *v16; // x24
  unsigned long v17; // d0
  unsigned long v18; // q0
  unsigned long v19; // q1
  
  v13 = *a1;
  if (v13) { // branch-flip
    if (v13 != 1) { // branch-flip
      v2 = *(unsigned int *)&a1[4];
      v14 = a1[3];
      if (v14) { // branch-flip
        v15 = (unsigned long *)a1[2];
        v12 = v14 * 0x30;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,8);
        if (!v6)
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        v7 = (unsigned int *)(v6 + 0x28);
        v9 = v14;
        do {
          if (!v12) break;
          v10 = v15[4];
          v3 = *(unsigned int *)&v15[5];
          v16 = &v15[6];
          v17 = *v15;
          v18 = v15[1];
          v19 = v15[3];
          *(unsigned long *)&v7[-6] = v15[2];
          *(unsigned long *)&v7[-4] = v19;
          *(unsigned long *)&v7[-10] = v17;
          *(unsigned long *)&v7[-8] = v18;
          *(unsigned long *)&v7[-2] = v10;
          v8 = &v7[0xc];
          *v7 = v3;
          v12 -= 0x30;
          v9 -= 1;
          v7 = v8;
          v15 = v16;
        } while (v9);
      }
      else {
        v6 = 8;
      }
      a0[1] = v14;
      a0[2] = v6;
      a0[3] = v14;
      *(unsigned int *)&a0[4] = v2;
    }
    else {
      __RNvXsA_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBN_5btree11BTreeNodeIdEj4_ENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&a0[1],&a1[1]);
    }
  }
  else {
    v2 = *(unsigned int *)&a1[0x22];
    v1 = *(unsigned int *)&a1[1];
    if (v1) {
      v14 = 0;
      do {
        v11 = *(long **)((long)a1 + v14 + 0x10);
        v6 = *v11;
        *v11 = v6 + 1;
        if (v6 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x10090e85c))(); // jump-as-call
          return;
        }
        if (v14 == 0x100)
          __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x10953d160);
        *(long **)((long)v5 + v14) = v11;
        v14 += 8;
      } while (v1 * 8UL - v14);
    }
    v4[0] = v1;
    memcpy(&a0[1],v4,0x108);
    *(unsigned int *)&a0[0x22] = v2;
  }
  *a0 = v13;
  return;
}
