// Entry: 14175bfb0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14175bfb0(longlong *param_1,longlong *param_2,undefined4 param_3,undefined1 param_4,
                  undefined1 param_5)

{
  int iVar1;
  char cVar2;
  undefined4 uVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  longlong *plVar8;
  longlong lVar9;
  undefined1 auStack_188 [32];
  undefined1 uStack_168;
  undefined4 uStack_160;
  undefined4 uStack_158;
  char acStack_148 [8];
  longlong *plStack_140;
  int iStack_138;
  undefined4 uStack_134;
  longlong lStack_130;
  undefined8 uStack_128;
  undefined4 uStack_120;
  undefined8 uStack_11c;
  longlong **pplStack_110;
  longlong **pplStack_108;
  undefined8 uStack_100;
  undefined8 uStack_f8;
  longlong *plStack_f0;
  undefined8 *puStack_e8;
  int iStack_e0;
  undefined1 auStack_d8 [8];
  undefined8 uStack_d0;
  code *pcStack_c8;
  longlong *plStack_b8;
  longlong lStack_a8;
  undefined8 uStack_a0;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  code *pcStack_88;
  longlong *plStack_78;
  longlong lStack_68;
  undefined8 uStack_60;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  ulonglong uStack_40;
  
  uStack_40 = _DAT_146061e68 ^ (ulonglong)auStack_188;
  plStack_f0 = param_2;
  uVar4 = func_0x0001414e1470();
  FUN_1414f8ff0(uVar4);
  uVar3 = 1;
  lVar5 = func_0x00014153d070(param_1);
  if ((lVar5 != 0) && (lVar5 = func_0x000140b1c200(lVar5), lVar5 != 0)) {
    uVar3 = *(undefined4 *)(lVar5 + 0x80);
  }
  acStack_148[0] = '\0';
  pplStack_110 = &plStack_140;
  pplStack_108 = &plStack_140;
  plStack_140 = (longlong *)0x0;
  iStack_138 = (int)param_2[1];
  lVar9 = (longlong)iStack_138;
  lVar5 = *param_2;
  if (iStack_138 == 0) {
    uStack_134 = 0;
  }
  else {
    FUN_1408132f0(&plStack_140,iStack_138,0);
    func_0x0001443f7454(plStack_140,lVar5,lVar9 * 2);
  }
  puVar6 = (undefined8 *)FUN_141d7df70(&pplStack_108,&UNK_144adb9c0,1);
  uVar4 = *puVar6;
  uVar7 = func_0x000141d65d10();
  uVar4 = func_0x000141d68ba0(uVar7,uVar4);
  uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
  uStack_160 = CONCAT31(uStack_160._1_3_,param_5);
  uStack_168 = param_4;
  uStack_158 = uVar3;
  cVar2 = FUN_141244a20(uVar4,uVar7,acStack_148,&plStack_140);
  if (cVar2 != '\0') {
    if (acStack_148[0] == '\x03') {
      puVar6 = (undefined8 *)FUN_141d7df70(&pplStack_108,&UNK_144bc1458,1);
      uVar4 = FUN_141534920(param_1);
      FUN_14155c700(uVar4,param_1,*puVar6);
    }
    if ((param_1[0xf9] != 0) && (lVar5 = FUN_1431c7f80(), lVar5 != 0)) {
      lVar9 = param_1[0xf9];
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(lVar9 + 0x38)) &&
         ((*(longlong *)(*(longlong *)(lVar9 + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) ==
           lVar5 + 0x30 && (lVar9 != 0)))) {
        puVar6 = (undefined8 *)FUN_141d7df70(&pplStack_108,&UNK_144bc1468,1);
        lVar5 = FUN_14314bc10(param_1,param_1[0xf9],*puVar6);
        if (lVar5 != 0) {
          lVar9 = FUN_1431c7f80();
          if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
            pplStack_110 = (longlong **)0x0;
            puVar6 = (undefined8 *)FUN_141d7df70(&plStack_140,&UNK_144bc1488,1);
            uVar3 = FUN_141a594e0(param_1,*puVar6,100000000,pplStack_110);
            func_0x00014313b830(lVar5,uVar3);
          }
        }
      }
    }
    uStack_f8 = 0;
    FUN_141f88ac0(&uStack_100,param_1);
    plStack_140 = &lStack_130;
    lStack_130 = 0;
    iVar1 = (int)param_2[1];
    lVar5 = *param_2;
    uStack_128 = CONCAT44(uStack_128._4_4_,iVar1);
    if (iVar1 == 0) {
      uStack_128 = 0;
    }
    else {
      FUN_1408132f0(&lStack_130,iVar1,0);
      func_0x0001443f7454(lStack_130,lVar5,(longlong)iVar1 * 2);
    }
    uStack_11c = uStack_100;
    plStack_78 = (longlong *)0x0;
    uStack_120 = param_3;
    plStack_78 = (longlong *)FUN_141cb3430(0x28);
    *plStack_78 = (longlong)&UNK_144b838f8;
    plStack_140 = plStack_78 + 1;
    *plStack_140 = 0;
    *plStack_140 = lStack_130;
    lStack_130 = 0;
    *(undefined4 *)(plStack_78 + 2) = (undefined4)uStack_128;
    *(undefined4 *)((longlong)plStack_78 + 0x14) = uStack_128._4_4_;
    uStack_128 = 0;
    *(undefined4 *)(plStack_78 + 3) = uStack_120;
    *(undefined8 *)((longlong)plStack_78 + 0x1c) = uStack_11c;
    *plStack_78 = (longlong)&UNK_144b83918;
    if (plStack_140 != (longlong *)0x0) {
      pcStack_88 = FUN_1417591c0;
    }
    lVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    if (*(longlong *)(lVar5 + 0x180) == 0) {
      uVar4 = *(undefined8 *)(lVar5 + 0x368);
    }
    else {
      uVar4 = *(undefined8 *)(*(longlong *)(lVar5 + 0x180) + 0xd0);
    }
    puStack_e8 = (undefined8 *)0x0;
    iStack_e0 = 0;
    FUN_141f88ac0(auStack_d8,0);
    uStack_d0 = 0;
    pcStack_c8 = pcStack_88;
    plStack_b8 = plStack_78;
    plStack_78 = (longlong *)0x0;
    lStack_a8 = lStack_68;
    uStack_a0 = uStack_60;
    uStack_98 = uStack_58;
    uStack_94 = uStack_54;
    uStack_90 = uStack_50;
    uStack_8c = uStack_4c;
    pcStack_88 = (code *)0x0;
    uStack_160 = 0xbf800000;
    uStack_168 = 0;
    FUN_1439f21d0(uVar4,&uStack_f8,&puStack_e8,0x3e99999a);
    if (pcStack_c8 != (code *)0x0) {
      plVar8 = &lStack_a8;
      if (plStack_b8 != (longlong *)0x0) {
        plVar8 = plStack_b8;
      }
      (**(code **)(*plVar8 + 0x10))();
    }
    if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_e8)(puStack_e8,0);
      if (puStack_e8 != (undefined8 *)0x0) {
        puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
      }
      iStack_e0 = 0;
    }
    if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_e8)(puStack_e8,0);
      if (puStack_e8 != (undefined8 *)0x0) {
        puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
      }
      iStack_e0 = 0;
    }
    if (puStack_e8 != (undefined8 *)0x0) {
      FUN_141ca4720();
    }
    if (pcStack_88 != (code *)0x0) {
      plVar8 = &lStack_68;
      if (plStack_78 != (longlong *)0x0) {
        plVar8 = plStack_78;
      }
      (**(code **)(*plVar8 + 0x10))();
    }
    if (lStack_130 != 0) {
      FUN_141ca4720();
    }
  }
  if (*param_2 != 0) {
    FUN_141ca4720();
  }
  FUN_1443f1b00(uStack_40 ^ (ulonglong)auStack_188);
  return;
}


