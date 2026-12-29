// Generated c pseudocode; not original source.
// Address: 0x10093a860; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection13validate_baseNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1g_ECs8hsSsqM5tuH_9delta_app(long *a0,void *a1,void *a2) // return-dupe x2
{
  char v1 [40]; // stack - 0x90
  unsigned long v2; // stack - 0x2b0 | x9
  long v3; // d0 | stack - 0x60 | x8
  long v4; // stack - 0x2c4 | x9
  long v5; // stack - 0x2bc | x11
  long v6; // stack - 0x2a8 | x8
  long v7; // stack - 0x2a0 | x1
  unsigned int v8; // stack - 0x298
  char v9; // stack - 0x68 | w8
  long v10; // q0 | stack - 0x58
  char v11 [16]; // q1 | stack - 0x50
  char v12 [16]; // q0 | stack - 0x40
  
  if (*(char *)&a0[5] != '\x01')
    return 0;
  if (((unsigned char *)a2)[0x310] & 1) {
    if (!(((unsigned char *)a1)[0x310] & 1))
      return 1;
    v4 = SUB168(*(char (*)[16])((long)a1 + 0x311),0);
    v5 = SUB168(*(char (*)[16])((long)a1 + 0x311),8);
    return (*(long *)((long)a2 + 0x311) != v4 || *(long *)((long)a2 + 0x319) != v5) || *(int *)((long)a2 + 0x321) != *(int *)((long)a1 + 0x321);
  }
  if (((unsigned char *)a1)[0x310] & 1)
    return 1;
  v6 = ((long *)a2)[0x27];
  if (((long *)a2)[0x24]) { // branch-flip
    if (v6)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v2 = 0;
    v6 = (long)a2 + 0x120;
  }
  else {
    v2 = 1;
    if (!v6)
      v2 = 2;
  }
  v7 = (long)a2 + 0x118;
  v8 = 0;
  v3 = *a0;
  v10 = a0[1];
  *(unsigned __int128 *)v11 = *(char (*)[16])&a0[2];
  *(unsigned __int128 *)v12 = *(char (*)[16])&a0[4];
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeCs8hsSsqM5tuH_9delta_app(v1,v7,&v2,&v3);
  if (v9 == '\x02')
    return 1;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25direct_extent_from_cursorCs8hsSsqM5tuH_9delta_app(&v3,&v2,a0);
  return v3 == 2;
}
