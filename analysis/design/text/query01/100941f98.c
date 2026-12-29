// Generated c pseudocode; not original source.
// Address: 0x100941f98; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan14resolve_anchorNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_ECs8hsSsqM5tuH_9delta_app(unsigned char *a0,unsigned long a1,unsigned long a2,long a3,void *a4) // return-dupe x3
{
  unsigned char v1; // stack - 0x90 | w8 | w9
  long v2; // stack - 0x80 | x24
  long v3; // d0 | stack - 0x80 | x24
  long v4; // stack - 0x98 | x8
  unsigned long v5; // x0
  unsigned long v6; // x20
  unsigned long v7; // q0
  unsigned long v8; // d1
  unsigned long v9; // q1
  unsigned char v10; // stack - 0x90 | w9
  unsigned int v11; // stack - 0x8f
  undefined3 v12; // stack - 0x8b
  long v13; // stack - 0x88 | x11
  unsigned long v14; // q0 | stack - 0x78 | w8
  char v15 [16]; // q1 | stack - 0x70 | x10
  char v16 [16]; // q0 | stack - 0x60
  
  if (a3 != -1) { // branch-flip
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan13visible_spansNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&v3,a2,a3,a3 + 1);
    v2 = v3;
    if (v3 != -1) {
      v6 = (v14 >> 8 & 0xffffffff) << 8 | v14 & 0xffffff0000000000 | v14 & 0xff;
      if (*(unsigned long *)v15) { // branch-flip
        v1 = *(unsigned char *)(v6 + 0x30);
        ((unsigned long *)a4)[0x13] = *(unsigned long *)(v6 + 8);
        v7 = *(unsigned long *)(v6 + 0x18);
        v8 = *(unsigned long *)(v6 + 0x20);
        v9 = *(unsigned long *)(v6 + 0x28);
        ((unsigned long *)a4)[0x14] = *(unsigned long *)(v6 + 0x10);
        ((unsigned long *)a4)[0x15] = v7;
        ((unsigned long *)a4)[0x16] = v8;
        ((unsigned long *)a4)[0x17] = v9;
        ((unsigned char *)a4)[0xc0] = v1 & 1;
        v3 = *(long *)(v6 + 8);
        v14 = *(unsigned long *)(v6 + 0x10);
        *(unsigned __int128 *)v15 = *(char (*)[16])(v6 + 0x18);
        *(unsigned __int128 *)v16 = *(char (*)[16])(v6 + 0x28);
        __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span18resolve_span_innerNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1z_NCINvB2_12resolve_spanB1e_B1z_B1z_E0NCB2E_s_0NCB2E_s0_0ECs8hsSsqM5tuH_9delta_app(&v4,a1,a2,&v3,1);
        if (v4 != -1) { // branch-flip
          v5 = (unsigned long)v11 << 8 | (unsigned long)v12 << 0x28 | (unsigned long)v10;
          if (v13) { // branch-flip
            v7 = *(unsigned long *)(v5 + 0x10);
            v8 = *(unsigned long *)(v5 + 0x18);
            v9 = *(unsigned long *)(v5 + 0x20);
            *(unsigned long *)a0 = *(unsigned long *)(v5 + 8);
            *(unsigned long *)&a0[8] = v7;
            *(unsigned long *)&a0[0x10] = v8;
            *(unsigned long *)&a0[0x18] = v9;
            *(char (*)[16])&a0[0x20] = *(char (*)[16])(v5 + 0x28);
          }
          else {
            *a0 = 2;
            a0[0x28] = 2;
          }
          if (v4)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 * 0x38,8);
          if (!v2)
            return;
        }
        else {
          v1 = 2;
          if (v10 != 3)
            v1 = v10;
          *a0 = v1;
          a0[0x28] = 2;
          if (!v2)
            return;
        }
      }
      else {
        *a0 = 2;
        a0[0x28] = 2;
        if (!v3)
          return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x38,8); // tail-call
      return;
    }
    *a0 = v14;
  }
  else {
    *a0 = 7;
  }
  a0[0x28] = 2;
  return;
}
