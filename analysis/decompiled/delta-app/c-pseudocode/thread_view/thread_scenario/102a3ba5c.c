// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_scenario::rendering::populate_thread_scenario
// Address: 0x102a3ba5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8IpwkmZUuEM_11thread_view15thread_scenario9rendering24populate_thread_scenario(char (*a0)[16],long a1,unsigned long a2,struct_20 *a3) // return-dupe
{
  long v1; // d0 | stack - 0x170 | stack - 0xb0 | x8
  long v2; // d0 | stack - 0x170 | stack - 0xb0 | x8
  char v3 [16]; // q0 | stack - 0xf8
  unsigned long v4; // q0 | stack - 0x168 | stack - 0xa8
  unsigned long v5; // d1 | stack - 0x160 | stack - 0xa0
  unsigned long v6; // q1 | stack - 0x158 | stack - 0x98
  char v7 [16]; // q0 | stack - 0x150 | stack - 0x90
  unsigned long v8; // d1 | stack - 0x140 | stack - 0x80
  unsigned long v9; // q1 | stack - 0x138 | stack - 0x78
  unsigned long v10; // d0 | stack - 0x130 | stack - 0x70
  unsigned long v11; // q0 | stack - 0x128 | stack - 0x68
  unsigned long v12; // d1 | stack - 0x120 | stack - 0x60
  unsigned long v13; // q1 | stack - 0x118 | stack - 0x58
  unsigned long v14; // d0 | stack - 0x110 | stack - 0x50
  unsigned long v15; // q0 | stack - 0x108 | stack - 0x48
  unsigned long v16; // stack - 0x100 | stack - 0x40 | x8
  unsigned long v17; // stack - 0xe8 | x8
  long v18; // stack - 0xe0 | x8
  unsigned long v19; // stack - 0xd8
  long v20; // stack - 0xc8 | x8
  unsigned long v21; // stack - 0xc0
  unsigned long v22; // q0 | stack - 0x168 | stack - 0xa8
  unsigned long v23; // d1 | stack - 0x160 | stack - 0xa0
  unsigned long v24; // q1 | stack - 0x158 | stack - 0x98
  char v25 [16]; // q0 | stack - 0x150 | stack - 0x90
  char v26 [16]; // d1 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x80
  unsigned long v27; // d0 | stack - 0x130 | stack - 0x70
  unsigned long v28; // q0 | stack - 0x128 | stack - 0x68
  unsigned long v29; // d1 | stack - 0x120 | stack - 0x60
  unsigned long v30; // q1 | stack - 0x118 | stack - 0x58
  unsigned long v31; // d0 | stack - 0x110 | stack - 0x50
  unsigned long v32; // q0 | stack - 0x108 | stack - 0x48
  unsigned long v33; // stack - 0x100 | stack - 0x40 | x8
  
  __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator3new(&v2,a1 + 0x290);
  if (v2 == -1) {
    *(unsigned long *)*a0 = 0;
    ((unsigned long *)*a0)[1] = 8;
    *(unsigned long *)a0[1] = 0;
    return;
  }
  v10 = v27;
  v11 = v28;
  v12 = v29;
  v13 = v30;
  v14 = v31;
  v15 = v32;
  v16 = v33;
  v1 = v2;
  v4 = v22;
  v5 = v23;
  v6 = v24;
  memcpy(&v7,&v25,0x10);
  v8 = *(unsigned long *)v26;
  v9 = *(unsigned long *)&v26[8];
  do {
  } while (__RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator11append_next(&v1,a1 + 0x290) & 1);
  v27 = v10;
  v28 = v11;
  v29 = v12;
  v30 = v13;
  v31 = v14;
  v32 = v15;
  v33 = v16;
  v2 = v1;
  v22 = v4;
  v23 = v5;
  v24 = v6;
  *(unsigned long *)&v26[8] = v9;
  *(unsigned long *)v26 = v8;
  memcpy(&v25,&v7,0x10);
  __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator6finish(v3,&v2,a1 + 0x290);
  *a0 = *(unsigned __int128 *)v3;
  *(unsigned long *)a0[1] = v17;
  __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView28move_cursor_to_end_of_thread(a1,a3);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a3->field_0x0,a3->field_0x8,a3->field_0xc);
  if (v18)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v18 * 0x88,8);
  if (!v20)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v20 * 0x88,8);
  return;
}
