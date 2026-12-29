// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::remote::TestDeltaRemote>::new_with_background
// Address: 0x106289d30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote19new_with_background(unsigned long a0,struct_95 *a1)
{
  char v1 [16]; // q0 | stack - 0xa0 | stack - 0xa8
  char v2 [16]; // q1 | stack - 0x60 | stack - 0x68
  char v3 [16]; // stack - 0x108
  char v4 [16]; // q0 | stack - 0x120 | stack - 0xa0 | stack - 0xa8 | x8
  unsigned long v5; // stack - 0x120 | stack - 0xa8 | x8
  long v6; // tmp_ldxn | x8
  char (*v7)[16]; // x0
  long *v8; // x2
  char v9 [16]; // q1 | stack - 0x110 | stack - 0x98
  char v10 [16]; // q2 | stack - 0x100 | stack - 0x88
  unsigned long v11; // d2 | stack - 0x68 | stack - 0xe0
  unsigned long v12; // q2 | stack - 0x60 | stack - 0xd8
  unsigned long v13; // d0 | stack - 0x58 | stack - 0xd0
  unsigned long v14; // q0 | stack - 0x50 | stack - 0xc8
  unsigned long v15; // d1 | stack - 0x48 | stack - 0xc0
  unsigned long v16; // q1 | stack - 0x40 | stack - 0xb8
  unsigned long v17; // stack - 0xa0
  char v18 [16]; // q1 | q3 | stack - 0x98
  char v19 [16]; // q2 | stack - 0x88
  unsigned long v20; // d0 | stack - 0x78
  unsigned long v21; // q0 | stack - 0x70
  unsigned long v22; // d2 | stack - 0x68
  unsigned long v23; // q2 | stack - 0x60
  unsigned long v24; // d0 | stack - 0x58 | x8
  unsigned long v25; // q0 | stack - 0x50
  unsigned long v26; // d1 | stack - 0x48
  unsigned long v27; // q1 | stack - 0x40
  char v28; // stack - 0x37 | w8
  
  __RNvMsf_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_22InMemoryStorageBackend3new(&v5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8);
  if (v7) { // branch-flip
    *(unsigned long *)&v2[8] = v23;
    *(unsigned long *)v2 = v22;
    v7[2] = *(unsigned __int128 *)v19;
    *(unsigned long *)v7[3] = v20;
    *(unsigned long *)&v7[3][8] = v21;
    v7[4] = *(unsigned __int128 *)v2;
    *(unsigned long *)v7[5] = v24;
    *(unsigned long *)&v1[8] = v17;
    *(unsigned long *)v1 = v5;
    *v7 = *(unsigned __int128 *)v1;
    v7[1] = *(unsigned __int128 *)v18;
    *(unsigned __int128 *)v4 = ZEXT816(8) << 0x40;
    *(unsigned long *)&v3[8] = 0;
    *(unsigned long *)v3 = *(unsigned long *)&v9[8];
    *(unsigned __int128 *)v9 = *(unsigned __int128 *)v3 << 0x40;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20TransactionalStorage24new_with_worker_backends(&v5,v7,0x10994d710,v4,a1,1);
    if (v28 != '\x02') {
      v11 = v22;
      v12 = v23;
      v13 = v24;
      v14 = v25;
      v15 = v26;
      v16 = v27;
      *(unsigned long *)&v4[8] = v17;
      *(unsigned long *)v4 = v5;
      memcpy(&v9,&v18,0x10);
      memcpy(&v10,&v19,0x10);
      v8 = a1->field_0x0;
      v6 = *v8;
      *v8 = v6 + 1;
      if (0 <= v6) {
        __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote10from_parts(a0,0,v8,a1->field_0x8,v4);
        return;
      }
      (*(void *)SoftwareBreakpoint(1,0x106289e5c))(); // jump-as-call, return-dupe
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
  }
  *(unsigned long *)v4 = v5;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("failed to create in-memory storage for TestDeltaRemotea loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x36,v4,0x10994b7b0,0x10994b9d8);
  (*(void *)SoftwareBreakpoint(1,0x106289e5c))();
  return;
}
