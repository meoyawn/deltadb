// Generated c pseudocode; not original source.
// Address: 0x1060873c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(void *a0,long *a1)
{
  unsigned long v1; // stack - 0x278 | x8
  long v2; // x24
  char v3; // stack - 0x268 | w8
  unsigned long v4; // tmp
  long *v5; // x22 | x8 | x9
  long *v6; // x28
  unsigned long v7; // stack - 0x270 | x9
  char v8 [15]; // stack - 0x250 | stack - 0x267
  long v9; // x0
  unsigned long v10; // x1
  long *v11; // x22 | x8
  unsigned long v12; // x21
  long *v13; // x25
  long v14; // x26
  long *v15; // x28
  long v16; // d0 | x0 | x23
  char v17 [16]; // q0 | stack - 0x250 | stack - 0x267
  char v18; // stack - 0x268 | w8
  char v19 [15]; // stack - 0x250 | stack - 0x267
  char v20; // stack - 0x241 | stack - 0x258
  undefined7 v21; // stack - 0x240 | stack - 0x257
  char v22; // stack - 0x241
  undefined7 v23; // stack - 0x240
  
  v13 = (long *)*a1;
  v2 = a1[1];
  v14 = a1[3];
  v11 = &v13[v2 * -4 + -4];
  v5 = v11;
  if (v2)
    v5 = (long *)(v2 * 0x21 + 0x29);
  v1 = 0;
  if (v2)
    v1 = 8;
  if (v14) {
    v16 = *v13;
    v6 = &v13[1];
    v12 = CONCAT17(-(0 <= v16),CONCAT16(-('\0' <= (char)((unsigned long)v16 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v16 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v16 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v16 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v16 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v16 >> 8)),-('\0' <= (char)v16)))))))) & 0x8080808080808080;
    do {
      while (!v12) {
        v15 = &v6[1];
        v16 = *v6;
        v13 = &v13[-0x20];
        v12 = CONCAT17(-(0 <= v16),CONCAT16(-('\0' <= (char)((unsigned long)v16 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v16 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v16 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v16 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v16 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v16 >> 8)),-('\0' <= (char)v16)))))))) & 0x8080808080808080;
        v6 = v15;
      }
      v4 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v4 = LZCOUNT(v4 >> 0x20 | v4 << 0x20) & 0x78;
      v3 = ((char *)v13)[v4 * -4 + -0x18];
      v17 = *(char (*)[16])((long)v13 + v4 * -4 + -0x17);
      v23 = (undefined7)((unsigned long)*(unsigned long *)((long)v13 + v4 * -4 + -8) >> 8);
      v22 = SUB161(v17,0xf);
      v8._0_15_ = SUB1615(v17,0);
      if (v3 == '\x02') break;
      v21 = v23;
      v20 = v22;
      v7 = *(unsigned long *)((long)v13 + v4 * -4 + -0x20);
      v18 = v3;
      memcpy(&v19,&v8,0xf);
      v16 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_((long)a0 + 0x338,&v7);
      if ((v16) && (__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1d_16WorktreeSnapshotNtNtB8_9allocator12ArcAllocatorNtB1d_12WorktreeFileEB2k_E3getB1b_EB1f_(((unsigned long *)a0)[0x4c],&v7), v9)) {
        __RNvXsS_NtCs3D23YHuNlAj_7deltadb7historyINtB5_16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB5_12WorktreeFileENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v8,v9,v10);
        __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderINtNtCs3D23YHuNlAj_7deltadb7history16WorktreeSnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBP_12WorktreeFileEE4sendBR_(v16,v8);
      }
      v12 = v12 - 1 & v12;
      v14 -= 1;
    } while (v14);
  }
  if ((v2) && (v5))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v5,v1);
  return;
}
