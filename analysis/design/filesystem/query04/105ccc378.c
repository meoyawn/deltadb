// Generated c pseudocode; not original source.
// Address: 0x105ccc378; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6remove(unsigned long a0,char (*a1)[16])
{
  long v1; // stack - 0x98 | x23
  unsigned long v2; // stack - 0x80 | x9
  long v3; // x24
  unsigned long *v4; // x25
  char v5 [16]; // q0 | stack - 0x68 | stack - 0x80
  char v6 [16]; // q1 | stack - 0x70
  long v7; // stack - 0x90 | x21
  long v8; // stack - 0x88 | x8
  char v9; // stack - 0x78 | w8
  undefined7 v10; // stack - 0x77
  char v11; // stack - 0x70
  undefined7 v12; // stack - 0x6f
  char v13; // stack - 0x68
  undefined7 v14; // stack - 0x67
  unsigned long v15; // stack - 0x60 | x8
  
  v5 = *a1;
  v6 = a1[1];
  v10 = SUB167(v5,9);
  v9 = SUB161(v5,8);
  v2 = SUB168(v5,0);
  v14 = SUB167(v6,9);
  v13 = SUB161(v6,8);
  v12 = SUB167(v6,1);
  v11 = SUB161(v6,0);
  v15 = *(unsigned long *)a1[2];
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&v1,a0,&v2);
  if (v8) {
    v3 = v8 * 0x28;
    v4 = (unsigned long *)(v7 + 9);
    do {
      if (((char *)v4)[-1] == '\x02') break;
      v2 = *(unsigned long *)((long)v4 + -9);
      v11 = (char)((unsigned long)*v4 >> 0x38);
      v10 = (undefined7)*v4;
      v12 = (undefined7)v4[1];
      v5 = *(char (*)[16])((long)v4 + 0xf);
      v15 = SUB168(v5,8);
      v14 = SUB167(v5,1);
      v13 = SUB161(v5,0);
      v9 = ((char *)v4)[-1];
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,&v2);
      v4 = &v4[5];
      v3 -= 0x28;
    } while (v3);
  }
  if (v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1 * 0x28,8);
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a0,a1);
  return;
}
