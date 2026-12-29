// Entry: 141bad7f0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141bad7f0(undefined8 *param_1)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined1 auStackX_10 [8];
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 == (undefined8 *)0x0) {
    return (undefined8 *)0x0;
  }
  puVar2 = (undefined8 *)FUN_141d7e0a0(auStackX_10,&UNK_144ba67b8,1);
  uVar4 = *puVar2;
  uVar3 = FUN_143e11cf0();
  FUN_141f66f20(param_1,uVar4);
  FUN_141f65230(param_1 + 4,uVar4,uVar3,param_1);
  FUN_143d7c670(puVar1,param_1);
  *puVar1 = &UNK_144ba2a28;
  puVar1[0x44] = &UNK_144ba3268;
  puVar1[0x53] = &UNK_144ba32c0;
  puVar1[0x54] = &UNK_144ba32d8;
  puVar1[0x55] = &UNK_144ba3320;
  puVar1[0x56] = &UNK_144ba3348;
  *(undefined1 *)(puVar1 + 0x68) = 0;
  *(undefined4 *)((longlong)puVar1 + 0x35c) = 0x3e4ccccd;
  *(undefined4 *)(puVar1 + 0x6c) = 0x40a00000;
  *(undefined4 *)((longlong)puVar1 + 0x364) = 0x40a00000;
  *(undefined4 *)(puVar1 + 0x6d) = 0x40000000;
  *(undefined4 *)((longlong)puVar1 + 0x36c) = 0x3f800000;
  *(undefined4 *)(puVar1 + 0x6e) = 0xffffffff;
  *(undefined4 *)((longlong)puVar1 + 0x374) = 0;
  *(undefined4 *)(puVar1 + 0x6f) = 0xffffffff;
  *(undefined4 *)((longlong)puVar1 + 0x37c) = 0;
  *(undefined4 *)((longlong)puVar1 + 0x38c) = 0xffffffff;
  *(undefined4 *)(puVar1 + 0x72) = 0;
  puVar1[0x73] = 0;
  puVar1[0x74] = 0;
  puVar1[0x75] = 0;
  puVar1[0x76] = 0;
  *(undefined1 *)(puVar1 + 0x78) = 3;
  *(undefined4 *)((longlong)puVar1 + 0x3c4) = 0x3f000000;
  puVar1[0x79] = 0;
  puVar1[0x7a] = 0;
  *(undefined1 *)(puVar1 + 0x7b) = 0;
  *(undefined8 *)((longlong)puVar1 + 0x3dc) = 0;
  *(undefined1 *)((longlong)puVar1 + 0x3e4) = 3;
  puVar1[0x7d] = 0;
  puVar1[0x7e] = 0;
  puVar1[0x83] = 0;
  puVar1[0x84] = 0;
  puVar1[0x87] = _DAT_146106d00;
  *(undefined4 *)(puVar1 + 0x88) = _DAT_146106d08;
  *(undefined4 *)((longlong)puVar1 + 0x444) = 0;
  puVar1[0x89] = 0xb4;
  *(undefined4 *)(puVar1 + 0x8a) = 10;
  *(undefined8 *)((longlong)puVar1 + 0x454) = _DAT_146106cf0;
  *(undefined4 *)((longlong)puVar1 + 0x45c) = _DAT_146106cf8;
  puVar1[0x8c] = 0;
  *(undefined4 *)(puVar1 + 0x8d) = 0x41f00000;
  *(undefined4 *)((longlong)puVar1 + 0x46c) = 0xbf800000;
  *(undefined1 *)(puVar1 + 0x8e) = 0;
  puVar2 = (undefined8 *)FUN_141d7e0a0(auStackX_10,&UNK_144ba67e8,1);
  uVar4 = *puVar2;
  uVar3 = FUN_141ba5d50();
  uVar4 = FUN_141f1c790(puVar1,uVar4,uVar3,uVar3,1,0);
  puVar1[0x6a] = uVar4;
  return puVar1;
}


