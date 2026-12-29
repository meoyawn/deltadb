// Generated c pseudocode; not original source.
// Address: 0x105e701fc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXs_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB4_16TransactionGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(unsigned long *a0)
{
  char v1 [16]; // d0 | d1 | q0 | q1 | ram 0x1091dddb0 | stack - 0x100 | stack - 0xa8 | stack - 0xb0 | stack - 0xf8 | x8
  long v2; // stack - 0xb8 | x8
  long v3; // d0 | d1 | stack - 0x100 | stack - 0x70 | stack - 0xb0 | x8
  int v4; // w0
  unsigned long v5; // x8
  unsigned long *v6; // x20
  long v7; // d1 | stack - 0xa0 | stack - 0xf0 | x8
  long v8; // d0 | d1 | stack - 0x100 | stack - 0xb0 | x8
  unsigned long v9; // q0 | q1 | stack - 0xa8 | stack - 0xf8
  long v10; // d1 | stack - 0xa0 | stack - 0xf0
  char v11 [16]; // q0 | q1 | stack - 0x90 | stack - 0xe0
  unsigned long v12; // q1 | stack - 0x38 | stack - 0x78 | stack - 0xc8 | x19
  unsigned long v13; // q0 | q1 | stack - 0x68 | stack - 0xa8 | stack - 0xf8
  char v14 [16]; // q0 | q1 | stack - 0x50 | stack - 0x90 | stack - 0xe0
  
  if ((*(char *)&a0[2] == '\x01') && (!(((unsigned char *)a0)[0x11] & 1))) {
    v6 = (unsigned long *)*a0;
    v5 = *v6;
    if (0x7fffffffffffffff <= v5)
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10993ed18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v6 = v5 + 1;
    if (*(char *)&v6[0xe] != '\xff') {
      __RNvMs1_CsbMU4bRriP2c_8rusqliteNtB5_10Connection18prepare_with_flags(&v2,&v6[1],"ROLLBACKbind.tmp",8);
      if (v2 != 1) { // branch-flip
        v3 = v8;
        v13 = v9;
        memcpy(&v14,&v11,0x10);
        v4 = _sqlite3_bind_parameter_count(v12);
        if (v4) { // branch-flip
          v7 = v4;
          memcpy(&v1,&dat_1091dddb0,0x10);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v3);
          v8 = *(unsigned long *)v1;
        }
        else {
          __RNvMNtCsbMU4bRriP2c_8rusqlite9statementNtB2_9Statement29execute_with_bound_parameters(v1,v3,v12);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite9statement9StatementECs3D23YHuNlAj_7deltadb(&v3);
          v8 = *(unsigned long *)v1;
        }
      }
      else {
        *(unsigned long *)&v1[8] = v9;
        *(unsigned long *)v1 = v8;
        v7 = v10;
      }
      if (v8 != -1)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite5error5ErrorECs3D23YHuNlAj_7deltadb(v1);
      v5 = *v6 - 1;
    }
    *v6 = v5;
  }
  *(char *)a0[1] = 0;
  return;
}
