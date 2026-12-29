// Generated c pseudocode; not original source.
// Address: 0x1014fa678; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtCs3D23YHuNlAj_7deltadb14fragment_index20validate_edit_rangesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1b_5slice4iter4IterTINtNtNtB1b_3ops5range5RangejEB2i_EENCINvNtB2_9edit_plan30apply_edit_with_payload_rangesNtNtB4_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB42_E0EECsaMBZRxWanwt_11local_turns(char (*a0)[16],unsigned long a1,unsigned long *a2,unsigned long *a3,unsigned char a4,unsigned long a5) // return-dupe
{
  unsigned long v1; // x25
  unsigned long v2; // x24 | x9
  char v3 [16]; // q0 | stack - 0x80
  unsigned long *v4; // x0 | x21
  unsigned long *v5; // x1 | x21
  unsigned long *v6; // x1
  unsigned long v7; // x24 | x9
  long v8; // x20 | x23
  unsigned long v9; // d1 | stack - 0x70
  unsigned long v10; // q1 | stack - 0x68
  long v11; // stack - 0x60 | x19
  char v12; // stack - 0x58 | w8
  
  v8 = -1;
  v5 = a2;
  v7 = 0;
  do {
    if (v5 == a3) {
      ((char *)*a0)[8] = 2;
      return;
    }
    v6 = &v5[4];
    v1 = *v5;
    v2 = v5[1];
    v8 += 1;
  } while ((v7 <= v1 && v1 <= v2) && (v5 = v6, v7 = v2, !((a4 ^ 1) & a5 < v2)));
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
  if (v4) {
    *v4 = 1;
    v4[1] = v8;
    v4[2] = 1;
    v4[3] = v1;
    v4[4] = v2;
    v4[5] = 0;
    v4[0xb] = 0;
    v4[0xc] = 8;
    v4[0xd] = 0;
    *(char *)&v4[0xf] = 2;
    *(char *)&v4[0x18] = 2;
    *(char *)&v4[0x1e] = 2;
    v4[0x1f] = (unsigned long)((long)a3 - (long)a2) >> 5;
    v4[0x20] = 0;
    *(char *)&v4[0x21] = 0;
    __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(v3,a1,0);
    *a0 = *(unsigned __int128 *)v3;
    *(unsigned long *)a0[1] = v9;
    *(unsigned long *)&a0[1][8] = v10;
    *(unsigned long **)a0[2] = v4;
    a0[2][8] = v12;
    v8 = *(long *)(v11 + 0x68);
    if (v8) {
      v5 = (unsigned long *)(*(long *)(v11 + 0x60) + 0x20);
      do {
        if (2 <= *v5)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[-4],*v5 << 5,8);
        v5 = &v5[5];
        v8 -= 1;
      } while (v8);
    }
    if (*(long *)(v11 + 0x58))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v11 + 0x60),*(long *)(v11 + 0x58) * 0x28,8);
    if ((*(long *)(v11 + 0x28)) && (2 <= *(unsigned long *)(v11 + 0x50)))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v11 + 0x30),*(unsigned long *)(v11 + 0x50) << 5,8);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x120,8);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
