// Generated c pseudocode; not original source.
// Address: 0x105ec93f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsj_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_22InMemoryStorageBackendNtB5_14StorageBackend34history_versions_reaching_ancestor(char (*a0)[16],unsigned long a1,unsigned long a2,long a3,long a4,unsigned long a5) // return-dupe
{
  char v1 [16]; // q1 | stack - 0xac | stack - 0xb0 | w8
  int v2; // stack - 0xb0 | w8
  long v3; // d0 | stack - 0x68 | x1
  long v4; // stack - 0x50 | x2
  char v5 [12]; // stack - 0xac
  char v6 [16]; // q0 | stack - 0xa0
  unsigned long v7; // d0 | stack - 0x90
  unsigned long v8; // q0 | stack - 0x88
  unsigned long v9; // d1 | stack - 0x80
  unsigned long v10; // q1 | stack - 0x78
  unsigned long v11; // stack - 0x70 | x8
  unsigned long v12; // q0 | stack - 0x60
  unsigned long v13; // stack - 0x58 | x8
  long v14; // stack - 0x48 | x8
  unsigned long v15; // stack - 0x40 | x0
  unsigned long v16; // stack - 0x38 | x1
  unsigned long v17; // stack - 0x30 | x4
  char *v18; // sp | stack - 0x28 | x8
  
  v18 = &v2;
  v14 = a3 + a4 * 0x28;
  v2 = -1;
  v4 = a3;
  v15 = a1;
  v16 = a2;
  v17 = a5;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecbEINtB2_12SpecFromIterbINtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1k_3map3MapINtNtNtB1o_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENCNvXsj_NtNtB2V_7storage7backendNtB3O_22InMemoryStorageBackendNtB3O_14StorageBackend34history_versions_reaching_ancestor0EINtNtB1o_6result6ResultNtNtB1o_7convert10InfallibleNtNtB3Q_5error11SqliteErrorEEE9from_iterB2V_(&v3,&v4);
  if (v2 == -1) {
    *(long *)&(*a0)[8] = v3;
    *(unsigned long *)a0[1] = v12;
    *(unsigned long *)&a0[1][8] = v13;
    *(unsigned int *)*a0 = 0xffffffff;
    return;
  }
  *(unsigned long *)a0[2] = v7;
  *(unsigned long *)&a0[2][8] = v8;
  *(unsigned long *)a0[3] = v9;
  *(unsigned long *)&a0[3][8] = v10;
  *(unsigned long *)a0[4] = v11;
  memcpy(&v1[4],&v5,0xc);
  *(unsigned int *)v1 = v2;
  *a0 = *(unsigned __int128 *)v1;
  a0[1] = *(unsigned __int128 *)v6;
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
  return;
}
