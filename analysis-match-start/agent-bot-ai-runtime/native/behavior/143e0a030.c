// Entry: 143e0a030
// Status: ok

undefined8 * FUN_143e0a030(undefined8 *param_1)

{
  undefined8 *puVar1;
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 == (undefined8 *)0x0) {
    return (undefined8 *)0x0;
  }
  FUN_143da1a90(puVar1,param_1);
  *(byte *)((longlong)puVar1 + 0x89) = *(byte *)((longlong)puVar1 + 0x89) | 0x80;
  *(byte *)((longlong)puVar1 + 0x8a) = *(byte *)((longlong)puVar1 + 0x8a) | 0x10;
  *puVar1 = &UNK_14567c638;
  *(uint *)((longlong)puVar1 + 0x184) = *(uint *)((longlong)puVar1 + 0x184) & 0xfffffff0;
  *(byte *)((longlong)puVar1 + 0x19b) = *(byte *)((longlong)puVar1 + 0x19b) & 0xfc;
  *(uint *)(puVar1 + 0x35) = *(uint *)(puVar1 + 0x35) & 0xfffffffc;
  *(byte *)((longlong)puVar1 + 0x1cc) = *(byte *)((longlong)puVar1 + 0x1cc) & 0xfe;
  *(byte *)((longlong)puVar1 + 0x273) = *(byte *)((longlong)puVar1 + 0x273) & 0x90;
  puVar1[5] = &UNK_14567caa8;
  puVar1[0x16] = &UNK_14567cad8;
  puVar1[0x21] = 0;
  puVar1[0x22] = 0;
  puVar1[0x23] = 0;
  puVar1[0x24] = 0;
  puVar1[0x25] = 0;
  puVar1[0x26] = 0;
  puVar1[0x27] = puVar1;
  puVar1[0x28] = 0;
  puVar1[0x29] = 0;
  puVar1[0x2a] = 0;
  puVar1[0x2b] = 0;
  puVar1[0x2c] = 0xffffffffffffffff;
  *(undefined4 *)(puVar1 + 0x2d) = 0xffffffff;
  puVar1[0x2e] = 0xffffffffffffffff;
  puVar1[0x2f] = 0xffffffffffffffff;
  *(undefined4 *)(puVar1 + 0x30) = 0xffffffff;
  puVar1[0x31] = 0xffffffffffffffff;
  puVar1[0x32] = 0;
  puVar1[0x34] = 0;
  puVar1[0x36] = 0;
  puVar1[0x37] = 0;
  puVar1[0x38] = 0;
  *(undefined4 *)(puVar1 + 0x39) = 1;
  puVar1[0x3a] = 0;
  puVar1[0x3b] = 0;
  puVar1[0x3e] = 0;
  *(undefined4 *)(puVar1 + 0x3f) = 0;
  *(undefined4 *)((longlong)puVar1 + 0x1fc) = 0x80;
  *(undefined4 *)(puVar1 + 0x40) = 0xffffffff;
  *(undefined4 *)((longlong)puVar1 + 0x204) = 0;
  puVar1[0x42] = 0;
  *(undefined4 *)(puVar1 + 0x43) = 0;
  puVar1[0x44] = 0;
  puVar1[0x45] = 0;
  puVar1[0x48] = 0;
  *(undefined4 *)(puVar1 + 0x49) = 0;
  *(undefined4 *)((longlong)puVar1 + 0x24c) = 0x80;
  *(undefined4 *)(puVar1 + 0x4a) = 0xffffffff;
  *(undefined4 *)((longlong)puVar1 + 0x254) = 0;
  puVar1[0x4c] = 0;
  *(undefined4 *)(puVar1 + 0x4d) = 0;
  *(undefined1 *)(puVar1 + 0x50) = 0;
  *(undefined8 *)((longlong)puVar1 + 0x284) = 0;
  *(undefined4 *)((longlong)puVar1 + 0x28c) = 0;
  *(undefined2 *)(puVar1 + 0x4e) = 0;
  *(undefined1 *)((longlong)puVar1 + 0x272) = 0;
  return puVar1;
}


