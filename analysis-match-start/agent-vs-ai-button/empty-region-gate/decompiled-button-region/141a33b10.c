// Entry: 141a33b10
// Requested addresses: 141a33b10
// Status: ok

void FUN_141a33b10(longlong *param_1,byte param_2)

{
  char cVar1;
  undefined8 *puVar2;
  longlong lVar3;
  longlong *plVar4;
  undefined8 uVar5;
  int iVar6;
  longlong lVar7;
  longlong *plStackX_18;
  undefined1 auStackX_20 [8];
  longlong lStack_d8;
  int iStack_d0;
  undefined4 uStack_cc;
  char cStack_c8;
  undefined1 uStack_c7;
  longlong lStack_c0;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  longlong lStack_b0;
  int iStack_a8;
  undefined4 uStack_a4;
  undefined8 *puStack_a0;
  int iStack_98;
  int iStack_94;
  undefined8 uStack_90;
  longlong lStack_88;
  ulonglong uStack_80;
  longlong alStack_78 [2];
  undefined1 auStack_68 [64];
  
  FUN_141a004a0(&cStack_c8);
  cStack_c8 = (param_2 ^ 1) + 1;
  puVar2 = (undefined8 *)FUN_141d52820(&plStackX_18);
  uStack_90 = *puVar2;
  if (puStack_a0 != (undefined8 *)&DAT_144bea5f8) {
    iStack_98 = 0;
    iVar6 = 0;
    if (iStack_94 != 0x18) {
      FUN_140813ba0(&puStack_a0,0x18);
      iVar6 = iStack_98;
    }
    iStack_98 = iVar6 + 0x18;
    if (iStack_94 < iStack_98) {
      FUN_1408136b0(&puStack_a0);
    }
    *puStack_a0 = 0x4d002e00490055;
    puStack_a0[1] = 0x68006300740061;
    puStack_a0[2] = 0x5f0067006e0069;
    puStack_a0[3] = 0x740061006c0050;
    *(undefined4 *)(puStack_a0 + 4) = 0x6f0066;
    *(undefined4 *)((longlong)puStack_a0 + 0x24) = 0x6d0072;
    *(undefined4 *)(puStack_a0 + 5) = 0x50005f;
    *(undefined4 *)((longlong)puStack_a0 + 0x2c) = 0x43;
  }
  lVar3 = FUN_1414e04a0(param_1);
  if (lVar3 != 0) {
    uStack_c7 = *(undefined1 *)(lVar3 + 0x178);
    plVar4 = (longlong *)FUN_1414dbbd0(lVar3,&lStack_d8);
    if (&lStack_b0 != plVar4) {
      if (lStack_b0 != 0) {
        FUN_141ca4720();
      }
      lStack_b0 = *plVar4;
      *plVar4 = 0;
      iStack_a8 = (int)plVar4[1];
      uStack_a4 = *(undefined4 *)((longlong)plVar4 + 0xc);
      plVar4[1] = 0;
    }
    if (lStack_d8 != 0) {
      FUN_141ca4720();
    }
    FUN_1414e3d50(lVar3,&lStack_88,*(undefined1 *)(lVar3 + 0x178));
    lVar3 = func_0x0001414e1470(param_1);
    if (*(longlong *)(lVar3 + 0x28) != -1) {
      lVar3 = func_0x0001414e1470(param_1);
      plStackX_18 = &lStack_d8;
      lStack_d8 = 0;
      iStack_d0 = *(int *)(lVar3 + 0x38);
      lVar7 = (longlong)iStack_d0;
      uVar5 = *(undefined8 *)(lVar3 + 0x30);
      if (iStack_d0 == 0) {
        uStack_cc = 0;
      }
      else {
        FUN_1408132f0(&lStack_d8,iStack_d0,0);
        func_0x0001443f7454(lStack_d8,uVar5,lVar7 * 2);
      }
      if (lStack_b0 != 0) {
        FUN_141ca4720();
      }
      lStack_b0 = lStack_d8;
      iStack_a8 = iStack_d0;
      uStack_a4 = uStack_cc;
      uVar5 = func_0x0001414e1470(param_1);
      cVar1 = FUN_1414ee4d0(uVar5);
      if (cVar1 != '\0') {
        lVar3 = func_0x0001414e1470(param_1);
        uStack_c7 = *(undefined1 *)(lVar3 + 0x98);
        lVar3 = func_0x0001414e1470(param_1);
        FUN_140804c60(&lStack_b0,lVar3 + 0xb0);
        lVar3 = func_0x0001414e1470(param_1);
        FUN_140804c60(&lStack_88,lVar3 + 0xa0);
      }
    }
    uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar7 = FUN_1414a7550(uVar5);
    lVar3 = lStack_88;
    if (lVar7 != 0) {
      plStackX_18 = &lStack_d8;
      lStack_d8 = 0;
      iVar6 = (int)uStack_80;
      iStack_d0 = iVar6;
      if (iVar6 == 0) {
        uStack_cc = 0;
      }
      else {
        FUN_1408132f0(&lStack_d8,uStack_80 & 0xffffffff,0);
        func_0x0001443f7454(lStack_d8,lVar3,(longlong)iVar6 * 2);
      }
      uVar5 = FUN_1414a6210(lVar7,auStackX_20,&lStack_d8);
      plVar4 = (longlong *)FUN_141d8d130(uVar5,alStack_78);
      if (&lStack_c0 != plVar4) {
        if (lStack_c0 != 0) {
          FUN_141ca4720();
        }
        lStack_c0 = *plVar4;
        *plVar4 = 0;
        uStack_b8 = (undefined4)plVar4[1];
        uStack_b4 = *(undefined4 *)((longlong)plVar4 + 0xc);
        plVar4[1] = 0;
      }
      if (alStack_78[0] != 0) {
        FUN_141ca4720();
      }
    }
    if (lStack_88 != 0) {
      FUN_141ca4720();
    }
  }
  FUN_141a33670(param_1,1);
  uVar5 = FUN_141a00380(auStack_68,&cStack_c8);
  FUN_141b86fb0(param_1,uVar5);
  if (puStack_a0 != (undefined8 *)0x0) {
    FUN_141ca4720();
  }
  if (lStack_b0 != 0) {
    FUN_141ca4720();
  }
  if (lStack_c0 != 0) {
    FUN_141ca4720();
  }
  return;
}


