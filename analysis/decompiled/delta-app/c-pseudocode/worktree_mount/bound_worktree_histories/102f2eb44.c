// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::bound_worktree_histories
// Address: 0x102f2eb44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount24bound_worktree_histories(struct_38 *a0) // return-dupe x3
{
  unsigned long v1; // tmp
  long v2; // stack - 0x80 | x20
  long *v3; // stack - 0xa0 | x22 | x25 | x26
  unsigned long v4; // stack - 0x98 | x23 | x8
  long v5; // stack - 0x88 | x24
  long *v6; // stack - 0x90 | x25
  long *v7; // x25
  long *v8; // stack - 0xa0 | x22 | x25 | x26
  unsigned long v9; // x27
  long v10; // d0
  long v11; // d0 | x1
  unsigned long v12; // stack - 0x98 | x23 | x9
  long *v13; // stack - 0x90 | x25
  long v14; // stack - 0x88 | x24 | x8
  long v15; // stack - 0x80 | stack - 0x88 | x20 | x24
  long v16; // stack - 0x78 | x21
  
  __RNvCs22YO9kUvf1T_14worktree_mount10load_state(&v3);
  v4 = v12;
  if (!v3) {
    a0->field_0x0 = 0xffffffffffffffff;
    a0->field_0x8 = v12;
    return;
  }
  v2 = v15;
  v5 = v14;
  v11 = v12 + 1;
  v6 = &v3[1];
  v10 = *v3;
  v12 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
  v15 = v14;
  v13 = v6;
  v14 = (long)v3 + v11;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs22YO9kUvf1T_14worktree_mount20BoundWorktreeHistoryEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterNtB13_14MountRecordKeyNtB13_19WorktreeMountRecordENCNvB13_24bound_worktree_histories0EE9from_iterB13_(a0,&v3);
  if (v4) {
    if (v5) {
      v11 = *v3;
      v9 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
      v8 = v3;
      do {
        while (!v9) {
          v7 = &v6[1];
          v11 = *v6;
          v8 = &v8[-0x178];
          v9 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
          v6 = v7;
        }
        v1 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v9 = v9 - 1 & v9;
        v5 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&v8[-(int)((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) * 0x2fL + -0x2f]);
      } while (v5);
    }
    v11 = v4 * 0x179 + 0x181;
    if (v11)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v3[v4 * -0x2f + -0x2f],v11,8);
  }
  if (!v16)
    return;
  v4 = v16 * 0x11 & 0xfffffffffffffff8;
  v11 = v4 + v16 + 0x21;
  if (!v11)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v2 - v4) + -0x18,v11,8);
  return;
}
