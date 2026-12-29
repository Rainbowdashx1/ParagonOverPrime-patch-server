// Requested: 14187a360
// Entry: 14187a360
// End: 14187b2ed
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14187a360(longlong *param_1)

{
  bool bVar1;
  ulonglong uVar2;
  char cVar3;
  undefined1 uVar4;
  int iVar5;
  uint uVar6;
  undefined8 uVar7;
  longlong lVar8;
  longlong lVar9;
  longlong lVar10;
  longlong lVar11;
  undefined4 *puVar12;
  longlong lVar13;
  undefined8 *puVar14;
  int iVar15;
  uint uVar16;
  longlong *plVar17;
  float fVar18;
  ulonglong uStackX_8;
  undefined1 auStackX_10 [8];
  undefined8 uStack_38;
  undefined8 uStack_30;
  
  FUN_141594bc0();
  uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar8 = FUN_141534980(uVar7);
  if (lVar8 != 0) {
    uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
    FUN_14154a340(lVar8,uVar7);
  }
  lVar9 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar8 = 0;
  lVar9 = *(longlong *)(lVar9 + 0x120);
  if (lVar9 != 0) {
    lVar10 = FUN_141ad0c00();
    if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar9 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        == lVar10 + 0x30)) {
      lVar11 = func_0x0001443f746c(&UNK_144bd4300,&UNK_14457b294);
      lVar10 = 0;
      while (lVar13 = lVar11, lVar13 != 0) {
        lVar11 = func_0x0001443f746c(lVar13 + 2,&UNK_14457b294);
        lVar10 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x120);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x128);
      *(int *)(lVar10 + 0x128) = iVar15 + 1;
      if (*(int *)(lVar10 + 300) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar12 = (undefined4 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar12 = (undefined4)uStack_38;
      puVar12[1] = uStack_38._4_4_;
      puVar12[2] = (undefined4)uStack_30;
      puVar12[3] = uStack_30._4_4_;
      lVar11 = func_0x0001443f746c(&UNK_144bd4370,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x140);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x148);
      *(int *)(lVar10 + 0x148) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x14c) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar14 = (undefined8 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar14 = uStack_38;
      puVar14[1] = uStack_30;
      uStack_38 = (code *)&UNK_14188dc60;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd43e0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0xc0,param_1,&uStack_38,uStackX_8);
      uStack_38 = (code *)&UNK_14188dc60;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd43e0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x130,param_1,&uStack_38,uStackX_8);
      uStack_38 = (code *)&UNK_14188dc60;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd43e0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x150,param_1,&uStack_38,uStackX_8);
      lVar11 = func_0x0001443f746c(&UNK_144bd4450,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x170);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x178);
      *(int *)(lVar10 + 0x178) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x17c) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar12 = (undefined4 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar12 = (undefined4)uStack_38;
      puVar12[1] = uStack_38._4_4_;
      puVar12[2] = (undefined4)uStack_30;
      puVar12[3] = uStack_30._4_4_;
      lVar11 = func_0x0001443f746c(&UNK_144bd44c0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x180);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x188);
      *(int *)(lVar10 + 0x188) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x18c) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar14 = (undefined8 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar14 = uStack_38;
      puVar14[1] = uStack_30;
      uStack_38 = FUN_14189c8d0;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd4530,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x1b0,param_1,&uStack_38,uStackX_8);
      lVar11 = func_0x0001443f746c(&UNK_144bd4590,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x1e0);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x1e8);
      *(int *)(lVar10 + 0x1e8) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x1ec) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar12 = (undefined4 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar12 = (undefined4)uStack_38;
      puVar12[1] = uStack_38._4_4_;
      puVar12[2] = (undefined4)uStack_30;
      puVar12[3] = uStack_30._4_4_;
      lVar11 = func_0x0001443f746c(&UNK_144bd4600,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 0x1f0);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x1f8);
      *(int *)(lVar10 + 0x1f8) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x1fc) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar14 = (undefined8 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar14 = uStack_38;
      puVar14[1] = uStack_30;
      uStack_38 = (code *)&UNK_14188dc60;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd4670,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x220,param_1,&uStack_38,uStackX_8);
      uStack_38 = FUN_14188bfb0;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd46f0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x210,param_1,&uStack_38,uStackX_8);
      uStack_38 = FUN_141891600;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd4760,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0x200,param_1,&uStack_38,uStackX_8);
      uStack_38 = FUN_14189c8d0;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar11 = func_0x0001443f746c(&UNK_144bd4530,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      FUN_14156f560(*(longlong *)(lVar9 + 0x270) + 0xd0,param_1,&uStack_38,uStackX_8);
      lVar11 = func_0x0001443f746c(&UNK_144bd47d0,&UNK_14457b294);
      lVar10 = 0;
      while (lVar11 != 0) {
        lVar13 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
        lVar10 = lVar11;
        lVar11 = lVar13;
      }
      FUN_141d7e0a0(&uStackX_8,lVar10 + 4,1);
      uVar2 = uStackX_8;
      lVar10 = *(longlong *)(lVar9 + 0x270);
      plVar17 = (longlong *)(lVar10 + 800);
      FUN_141f88ac0(&uStack_38,0);
      uStack_30 = 0;
      FUN_141f88ac0(&uStack_38,param_1);
      uStack_30 = uVar2;
      cVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if ((uStack_30._4_4_ != 0 || cVar3 == '\0') &&
         (lVar11 = func_0x000141f8b2c0(&uStack_38), lVar11 != 0)) {
        func_0x000141f6db10(lVar11,uStack_30);
      }
      FUN_1415283a0(plVar17);
      iVar15 = *(int *)(lVar10 + 0x328);
      *(int *)(lVar10 + 0x328) = iVar15 + 1;
      if (*(int *)(lVar10 + 0x32c) < iVar15 + 1) {
        FUN_140813630(plVar17,iVar15);
      }
      puVar14 = (undefined8 *)((longlong)iVar15 * 0x10 + *plVar17);
      *puVar14 = uStack_38;
      puVar14[1] = uStack_30;
      uStack_38 = FUN_14188f980;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar10 = FUN_1414e1050(param_1);
      FUN_141870d20(lVar10 + 0xa98,&uStackX_8,param_1,&uStack_38);
      uStack_38 = FUN_14188fa40;
      uStack_30 = uStack_30 & 0xffffffff00000000;
      lVar10 = FUN_1414e1050(param_1);
      FUN_141870ea0(lVar10 + 0xab0,&uStackX_8,param_1,&uStack_38);
      FUN_14188fe40(param_1,*(undefined1 *)(*(longlong *)(lVar9 + 0x280) + 0x1f8));
    }
  }
  FUN_1418a2020(param_1);
  FUN_1418a1800(param_1);
  FUN_14189c8d0(param_1);
  lVar9 = FUN_14361e4a0(param_1,0);
  if ((lVar9 == 0) || (lVar9 = *(longlong *)(lVar9 + 0x228), lVar9 == 0)) {
LAB_14187af40:
    uVar4 = 0;
  }
  else {
    lVar10 = FUN_141aef960();
    if ((*(int *)(*(longlong *)(lVar9 + 0x10) + 0x38) < *(int *)(lVar10 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        != lVar10 + 0x30)) goto LAB_14187af40;
    if (param_1[0x66] == 0) goto LAB_14187af51;
    uVar4 = func_0x000140803190(lVar9);
  }
  FUN_1419f9e20(param_1[0x66],uVar4,0);
LAB_14187af51:
  plVar17 = (longlong *)param_1[0x66];
  if (plVar17 != (longlong *)0x0) {
    (**(code **)(*plVar17 + 0x280))(plVar17,1);
  }
  uVar7 = func_0x00014149cf20(param_1);
  FUN_1414bfef0(uVar7,2,1);
  lVar9 = FUN_1414e1050(param_1);
  bVar1 = false;
  *(int *)(lVar9 + 0x92c) = *(int *)(lVar9 + 0x92c) + 1;
  iVar15 = *(int *)(lVar9 + 0x92c);
  iVar5 = *(int *)(lVar9 + 0x920) + -1;
  lVar10 = (longlong)iVar5;
  if (-1 < iVar5) {
    lVar11 = lVar10 << 4;
    bVar1 = false;
    do {
      lVar13 = *(longlong *)(lVar9 + 0x918);
      if (((*(int *)(lVar11 + 8 + lVar13) == 0) ||
          (plVar17 = *(longlong **)(lVar11 + lVar13), plVar17 == (longlong *)0x0)) ||
         (cVar3 = (**(code **)(*plVar17 + 0x50))(plVar17,2), cVar3 == '\0')) {
        bVar1 = true;
      }
      lVar11 = lVar11 + -0x10;
      lVar10 = lVar10 + -1;
    } while (-1 < lVar10);
    iVar15 = *(int *)(lVar9 + 0x92c);
  }
  *(int *)(lVar9 + 0x92c) = iVar15 + -1;
  if (bVar1) {
    FUN_140807ca0((longlong *)(lVar9 + 0x918),0);
  }
  lVar9 = FUN_1414e04a0(param_1);
  if ((*(char *)(lVar9 + 0x178) == '\x05') &&
     (lVar9 = func_0x000141445db0(param_1), *(char *)(lVar9 + 0x1f2) == '\0')) {
    uVar7 = func_0x000141445db0(param_1);
    FUN_14145da20(uVar7,0);
    uVar7 = func_0x000141445db0(param_1);
    _guard_check_icall(uVar7,0);
  }
  lVar9 = FUN_14315a2a0(param_1);
  if (lVar9 != 0) {
    lVar10 = FUN_141b559b0();
    if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar9 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        == lVar10 + 0x30)) {
      iVar15 = *(int *)(lVar9 + 0xc);
      if (iVar15 < _DAT_1461958d4) {
        uVar16 = iVar15 >> 0x1f & 0xffff;
        uVar6 = iVar15 + uVar16;
        lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
                 (longlong)(int)((uVar6 & 0xffff) - uVar16) * 0x18;
      }
      else {
        lVar10 = 0;
      }
      if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
        FUN_141d7df70(&uStackX_8,&UNK_144bd4838,1);
        plVar17 = (longlong *)FUN_14156b690(lVar9 + 0x408,auStackX_10,param_1,&uStackX_8);
        param_1[0xa6] = *plVar17;
      }
    }
  }
  (**(code **)(*(longlong *)param_1[0x93] + 0x280))((longlong *)param_1[0x93],1);
  (**(code **)(*(longlong *)param_1[0x94] + 0x280))((longlong *)param_1[0x94],1);
  uStack_38 = FUN_14188af50;
  uStack_30 = uStack_30 & 0xffffffff00000000;
  lVar10 = func_0x0001443f746c(&UNK_144bd4850,&UNK_14457b294);
  lVar9 = 0;
  while (lVar10 != 0) {
    lVar11 = func_0x0001443f746c(lVar10 + 2,&UNK_14457b294);
    lVar9 = lVar10;
    lVar10 = lVar11;
  }
  FUN_141d7e0a0(&uStackX_8,lVar9 + 4,1);
  FUN_14156f560(param_1[0x93] + 0x2e8,param_1,&uStack_38,uStackX_8);
  uStack_38 = FUN_14188af50;
  uStack_30 = uStack_30 & 0xffffffff00000000;
  lVar10 = func_0x0001443f746c(&UNK_144bd4850,&UNK_14457b294);
  lVar9 = 0;
  while (lVar10 != 0) {
    lVar11 = func_0x0001443f746c(lVar10 + 2,&UNK_14457b294);
    lVar9 = lVar10;
    lVar10 = lVar11;
  }
  FUN_141d7e0a0(&uStackX_8,lVar9 + 4,1);
  FUN_14156f560(param_1[0x94] + 0x2e8,param_1,&uStack_38,uStackX_8);
  lVar9 = FUN_14361e4a0(param_1,0);
  if ((lVar9 != 0) && (lVar9 = *(longlong *)(lVar9 + 0x228), lVar9 != 0)) {
    lVar10 = FUN_141aef960();
    if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar9 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        == lVar10 + 0x30)) {
      iVar15 = *(int *)(lVar9 + 0xc);
      if (iVar15 < _DAT_1461958d4) {
        uVar16 = iVar15 >> 0x1f & 0xffff;
        uVar6 = iVar15 + uVar16;
        lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
                (longlong)(int)((uVar6 & 0xffff) - uVar16) * 0x18;
      }
      if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
        FUN_140804c60(param_1[0x93] + 0x2d0,lVar9 + 0x328);
        FUN_140804c60(param_1[0x94] + 0x2d0,lVar9 + 0x328);
      }
    }
  }
  uStack_30 = 0x141a721e9;
  uVar7 = func_0x000141736e80(param_1);
  uStack_30 = 0x141a721f1;
  fVar18 = (float)func_0x000141736fa0(uVar7);
  if (60.0 <= fVar18) {
    fVar18 = 60.0;
  }
                    /* WARNING: Could not recover jumptable at 0x000141a7220a. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*_DAT_1462cb020 + 0x2d8))(_DAT_1462cb020,fVar18);
  return;
}

