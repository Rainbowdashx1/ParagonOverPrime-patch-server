// Requested: 141ba8030
// Entry: 141ba8030
// End: 141ba80f1
// Status: ok

void FUN_141ba8030(undefined8 *param_1)

{
  undefined8 *puVar1;
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 != (undefined8 *)0x0) {
    FUN_1434b87d0(puVar1,param_1);
    *(undefined4 *)(puVar1 + 0x16) = 500000;
    *puVar1 = &UNK_144e206d0;
    puVar1[5] = &UNK_144e20ad8;
    puVar1[0x18] = 0;
    puVar1[0x19] = 0;
    puVar1[0x1a] = 0;
    *(undefined4 *)(puVar1 + 0x22) = 0;
    puVar1[0x25] = 0;
    puVar1[0x27] = 0;
    puVar1[0x28] = 0;
    puVar1[0x29] = 0;
    puVar1[0x2a] = 0;
    puVar1[0x2b] = 0;
    puVar1[0x2c] = 0;
    puVar1[0x2d] = 0;
    puVar1[0x2e] = 0;
    *(undefined1 *)(puVar1 + 0x1e) = 1;
    *(undefined4 *)((longlong)puVar1 + 0xf4) = 0x3f800000;
    *(undefined2 *)((longlong)puVar1 + 0x10c) = 1;
    *(undefined4 *)(puVar1 + 0x23) = 0xbf800000;
  }
  return;
}

