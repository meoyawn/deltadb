// Generated c pseudocode; not original source.
// Address: 0x100942168; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan14reusable_spansNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_ECs8hsSsqM5tuH_9delta_app(unsigned long a0,unsigned long a1,void *a2,long a3,long *a4,void *a5) // early-return x2, return-dupe
{
  long *v1; // x22
  long v2; // d0 | stack - 0x90 | x24
  unsigned int v3; // w0
  long *v4; // x22
  long v5; // x23
  long v6; // stack - 0x90 | x24
  char v7; // stack - 0x68 | w25
  char v8 [16]; // q0 | stack - 0x70
  undefined3 v9; // stack - 0x67 | stack - 0xb8 | w8
  char v10; // stack - 0x64 | stack - 0xb5 | w8
  undefined3 v11; // stack - 0xb4
  char v12 [16]; // q0 | stack - 0x88 | stack - 0xb0
  char v13 [16]; // q1 | stack - 0x78 | stack - 0xa0
  long v14; // q0 | stack - 0x88
  unsigned long v15; // stack - 0x80
  unsigned long v16; // stack - 0x78
  unsigned long v17; // stack - 0x70
  unsigned int v18; // stack - 0x68
  unsigned int v19; // stack - 0x64 | w8
  
  v6 = *a4;
  *(unsigned __int128 *)v12 = *(char (*)[16])&a4[1];
  *(unsigned __int128 *)v13 = *(char (*)[16])&a4[3];
  v7 = *(char *)&a4[5];
  v11 = (undefined3)((unsigned int)((unsigned int *)a4)[0xb] >> 8);
  v9 = (undefined3)*(unsigned int *)((long)a4 + 0x29);
  v10 = (char)((unsigned int *)a4)[0xb];
  if (!a3)
    return 0;
  a3 *= 0x38;
  v1 = &((long *)a2)[1];
  do {
    v4 = v1;
    v2 = *v4;
    v14 = v4[1];
    v16 = SUB168(*(char (*)[16])&v4[2],8);
    v15 = SUB168(*(char (*)[16])&v4[2],0);
    v8 = *(char (*)[16])&v4[4];
    v19 = SUB164(v8,0xc);
    v18 = SUB164(v8,8);
    v17 = SUB168(v8,0);
    v5 = v4[-1];
    if (__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan18insertion_overlapsNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v2,v5) & 1)
      return 0;
    if (v7 != '\x02') {
      v15 = SUB168(*(unsigned __int128 *)v12,8);
      v14 = SUB168(*(unsigned __int128 *)v12,0);
      v17 = SUB168(*(unsigned __int128 *)v13,8);
      v16 = SUB168(*(unsigned __int128 *)v13,0);
      v18 = CONCAT31(v9,v7);
      v19 = CONCAT31(v11,v10);
      v2 = v6;
      v3 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(a0,&v2,v4);
      if ((v3 & 0xff) == 0xfe)
        return 0;
      if ((v3 ^ 0xffffffff) & 0xff)
        return 0;
    }
    v6 = v5 + *v4 + -1;
    *(unsigned __int128 *)v12 = *(char (*)[16])&v4[1];
    *(unsigned __int128 *)v13 = *(char (*)[16])&v4[3];
    v7 = *(char *)&v4[5];
    v11 = (undefined3)((unsigned int)((unsigned int *)v4)[0xb] >> 8);
    v9 = (undefined3)*(unsigned int *)((long)v4 + 0x29);
    v10 = (char)((unsigned int *)v4)[0xb];
    a3 -= 0x38;
    v1 = &v4[7];
  } while (a3);
  if (((char *)a5)[0x28] == '\x02')
    return 1;
  if (v7 == '\x02')
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c1a8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v15 = SUB168(*(char (*)[16])&v4[1],8);
  v14 = SUB168(*(char (*)[16])&v4[1],0);
  v17 = SUB168(*(char (*)[16])&v4[3],8);
  v16 = SUB168(*(char (*)[16])&v4[3],0);
  v18._1_3_ = (undefined3)*(unsigned int *)((long)v4 + 0x29);
  v18 = CONCAT31(SUB43(v18,1),v7);
  v19 = ((unsigned int *)v4)[0xb];
  v2 = v6;
  return ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(a0,&v2,a5) ^ 0xffffffff) & 0xff) == 0;
}
