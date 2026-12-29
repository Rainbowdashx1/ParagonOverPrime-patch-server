// Function: FUN_1416883e0
// Entry: 1416883e0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1416883e0(longlong param_1,char param_2)

{
  code *pcVar1;
  longlong *plVar2;
  char cVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  longlong *plVar8;
  code *pcVar9;
  int iVar10;
  undefined1 auStack_f8 [32];
  undefined1 uStack_d8;
  undefined4 uStack_d0;
  longlong *plStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  undefined4 uStack_a8;
  undefined8 **ppuStack_a0;
  undefined8 *puStack_98;
  int iStack_90;
  undefined1 auStack_88 [8];
  undefined8 uStack_80;
  longlong lStack_78;
  longlong *plStack_68;
  longlong alStack_58 [4];
  ulonglong uStack_38;
  
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_f8;
  uStack_a8 = 0;
  lVar4 = *(longlong *)(param_1 + 0xa8);
  if (lVar4 == 0) {
    lVar4 = FUN_1434d1aa0();
  }
  if (*(longlong *)(lVar4 + 0x180) == 0) {
    uVar7 = *(undefined8 *)(lVar4 + 0x368);
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(lVar4 + 0x180) + 0xd0);
  }
  lVar4 = func_0x0001439ece80(uVar7,param_1 + 0x180);
  if (lVar4 != 0) {
    FUN_1439f2090(uVar7,*(undefined8 *)(param_1 + 0x180));
  }
  *(undefined8 *)(param_1 + 0x180) = 0;
  if (param_2 == '\0') {
    FUN_141668260(param_1,0x5a,0xffffffff);
  }
  FUN_141687760(param_1,0,0);
  if (*(longlong *)(param_1 + 0xa8) == 0) {
    FUN_1434d1aa0(param_1);
  }
  FUN_14167b040(param_1);
  uStack_b8 = FUN_14167b040;
  uStack_b0 = (ulonglong)uStack_b0._4_4_ << 0x20;
  lVar4 = *(longlong *)(param_1 + 0xa8);
  if (lVar4 == 0) {
    lVar4 = FUN_1434d1aa0(param_1);
  }
  if (*(longlong *)(lVar4 + 0x180) == 0) {
    uVar7 = *(undefined8 *)(lVar4 + 0x368);
  }
  else {
    uVar7 = *(undefined8 *)(*(longlong *)(lVar4 + 0x180) + 0xd0);
  }
  plStack_c8 = (longlong *)0x0;
  uStack_c0 = (ulonglong)uStack_c0._4_4_ << 0x20;
  uStack_a8 = 1;
  plVar5 = (longlong *)FUN_141cb53c0(0,0x30);
  iVar10 = 3;
  uStack_c0 = CONCAT44(uStack_c0._4_4_,3);
  plStack_c8 = plVar5;
  if (plVar5 != (longlong *)0x0) {
    *plVar5 = (longlong)&UNK_1444f7988;
    lVar4 = func_0x000141c467c0();
    plVar5[2] = lVar4;
    *plVar5 = (longlong)&UNK_144519d68;
    FUN_141f88ac0(plVar5 + 3,param_1);
    *(undefined4 *)(plVar5 + 4) = (undefined4)uStack_b8;
    *(undefined4 *)((longlong)plVar5 + 0x24) = uStack_b8._4_4_;
    *(int *)(plVar5 + 5) = (int)uStack_b0;
    *(uint *)((longlong)plVar5 + 0x2c) = uStack_b0._4_4_;
  }
  ppuStack_a0 = &puStack_98;
  puStack_98 = (undefined8 *)0x0;
  iStack_90 = 0;
  if (plVar5 != (longlong *)0x0) {
    (**(code **)(*plVar5 + 0x40))(plVar5,&puStack_98);
  }
  FUN_141f88ac0(auStack_88,0);
  uStack_80 = 0;
  lStack_78 = 0;
  plStack_68 = (longlong *)0x0;
  uStack_d0 = 0xbf800000;
  uStack_d8 = 1;
  FUN_1439f21d0(uVar7,param_1 + 0xb8,&puStack_98,0x43960000);
  if (lStack_78 != 0) {
    plVar8 = alStack_58;
    if (plStack_68 != (longlong *)0x0) {
      plVar8 = plStack_68;
    }
    (**(code **)(*plVar8 + 0x10))();
  }
  if ((iStack_90 != 0) && (puStack_98 != (undefined8 *)0x0)) {
    (**(code **)*puStack_98)(puStack_98,0);
    if (puStack_98 != (undefined8 *)0x0) {
      puStack_98 = (undefined8 *)FUN_141cb53c0(puStack_98,0,0);
    }
    iStack_90 = 0;
  }
  if ((iStack_90 != 0) && (puStack_98 != (undefined8 *)0x0)) {
    (**(code **)*puStack_98)(puStack_98,0);
    if (puStack_98 != (undefined8 *)0x0) {
      puStack_98 = (undefined8 *)FUN_141cb53c0(puStack_98,0,0);
    }
    iStack_90 = 0;
  }
  if (puStack_98 != (undefined8 *)0x0) {
    FUN_141ca4720();
  }
  puVar6 = (undefined8 *)0x0;
  if (plVar5 != (longlong *)0x0) {
    (**(code **)*plVar5)(plVar5,0);
    puVar6 = (undefined8 *)FUN_141cb53c0(plVar5,0,0);
    iVar10 = 0;
  }
  if ((iVar10 != 0) && (puVar6 != (undefined8 *)0x0)) {
    (**(code **)*puVar6)(puVar6,0);
    puVar6 = (undefined8 *)FUN_141cb53c0(puVar6,0,0);
  }
  if (puVar6 != (undefined8 *)0x0) {
    FUN_141ca4720(puVar6);
  }
  lVar4 = *(longlong *)(param_1 + 0xa8);
  if (lVar4 == 0) {
    lVar4 = FUN_1434d1aa0(param_1);
  }
  lVar4 = func_0x00014183ec60(lVar4);
  if ((lVar4 == 0) || (*(char *)(lVar4 + 0x823) != 'd')) {
    if (param_2 != '\0') goto code_r0x0001416886d5;
    plStack_c8 = (longlong *)0x0;
    uStack_c0 = 0;
    uVar7 = FUN_141c30140();
    lVar4 = *(longlong *)(param_1 + 0xa8);
    if (lVar4 == 0) {
      lVar4 = FUN_1434d1aa0(param_1);
    }
    FUN_14361bdd0(lVar4,uVar7,&plStack_c8);
    plVar5 = plStack_c8 + (int)uStack_c0;
    for (plVar8 = plStack_c8; plVar8 != plVar5; plVar8 = plVar8 + 1) {
      plVar2 = (longlong *)*plVar8;
      if (plVar2 != (longlong *)0x0) {
        lVar4 = FUN_141c30140();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(plVar2[2] + 0x38)) &&
           (*(longlong *)(*(longlong *)(plVar2[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
            lVar4 + 0x30)) {
          (**(code **)(*plVar2 + 0x6c0))(plVar2);
        }
      }
    }
    uStack_b8 = (code *)0x0;
    uStack_b0 = 0;
    uVar7 = FUN_141c22ea0();
    lVar4 = *(longlong *)(param_1 + 0xa8);
    if (lVar4 == 0) {
      lVar4 = FUN_1434d1aa0(param_1);
    }
    FUN_14361bdd0(lVar4,uVar7,&uStack_b8);
    pcVar1 = uStack_b8 + (longlong)(int)uStack_b0 * 8;
    for (pcVar9 = uStack_b8; pcVar9 != pcVar1; pcVar9 = pcVar9 + 8) {
      plVar5 = *(longlong **)pcVar9;
      puVar6 = (undefined8 *)FUN_141d7df70(&ppuStack_a0,&UNK_144b9bf50,1);
      cVar3 = FUN_14338a970(plVar5,*puVar6);
      if ((cVar3 == '\0') && (plVar5 != (longlong *)0x0)) {
        lVar4 = FUN_141c22ea0();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(plVar5[2] + 0x38)) &&
           (*(longlong *)(*(longlong *)(plVar5[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
            lVar4 + 0x30)) {
          (**(code **)(*plVar5 + 0x688))(plVar5);
        }
      }
    }
    lVar4 = *(longlong *)(param_1 + 0xa8);
    if (lVar4 == 0) {
      lVar4 = FUN_1434d1aa0(param_1);
    }
    FUN_1416161b0(lVar4);
    FUN_14177cfb0(*(undefined8 *)(param_1 + 0x118));
    if (*(longlong *)(param_1 + 0xa8) == 0) {
      FUN_1434d1aa0(param_1);
    }
    if (uStack_b8 != (code *)0x0) {
      FUN_141ca4720();
    }
  }
  else {
    if (param_2 == '\0') goto code_r0x000141688772;
code_r0x0001416886d5:
    plStack_c8 = (longlong *)0x0;
    uStack_c0 = 0;
    uVar7 = FUN_141c30140();
    lVar4 = *(longlong *)(param_1 + 0xa8);
    if (lVar4 == 0) {
      lVar4 = FUN_1434d1aa0(param_1);
    }
    FUN_14361bdd0(lVar4,uVar7,&plStack_c8);
    plVar5 = plStack_c8 + (int)uStack_c0;
    for (plVar8 = plStack_c8; plVar8 != plVar5; plVar8 = plVar8 + 1) {
      plVar2 = (longlong *)*plVar8;
      if (plVar2 != (longlong *)0x0) {
        lVar4 = FUN_141c30140();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(plVar2[2] + 0x38)) &&
           (*(longlong *)(*(longlong *)(plVar2[2] + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
            lVar4 + 0x30)) {
          (**(code **)(*plVar2 + 0x6c0))(plVar2);
        }
      }
    }
  }
  if (plStack_c8 != (longlong *)0x0) {
    FUN_141ca4720(plStack_c8);
  }
code_r0x000141688772:
  FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_f8);
  return;
}


