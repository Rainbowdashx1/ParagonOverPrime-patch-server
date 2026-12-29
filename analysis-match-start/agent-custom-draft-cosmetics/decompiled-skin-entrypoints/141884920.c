// Function: FUN_141884920
// Entry: 141884920
// Status: ok

void FUN_141884920(longlong *param_1)

{
  undefined4 *puVar1;
  int iVar2;
  ulonglong uVar3;
  char cVar4;
  uint uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  uint uVar10;
  longlong *plVar11;
  longlong lVar12;
  ulonglong uStackX_8;
  undefined4 uStack_28;
  undefined4 uStack_24;
  undefined8 uStack_20;
  
  func_0x0001431675d0();
  lVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar12 = 0;
  lVar6 = *(longlong *)(lVar6 + 0x120);
  if (lVar6 != 0) {
    lVar7 = FUN_141ad0c00();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      lVar8 = func_0x0001443f746c(&UNK_144bd4d50,&UNK_14457b294);
      lVar7 = 0;
      while (lVar9 = lVar8, lVar9 != 0) {
        lVar8 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
        lVar7 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x290);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x298);
      *(int *)(lVar7 + 0x298) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x29c) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd4dd0,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x140);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x148);
      *(int *)(lVar7 + 0x148) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x14c) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd4e40,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x210);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x218);
      *(int *)(lVar7 + 0x218) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x21c) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd4eb0,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x1d0);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x1d8);
      *(int *)(lVar7 + 0x1d8) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x1dc) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd4f30,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x1e0);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x1e8);
      *(int *)(lVar7 + 0x1e8) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x1ec) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd4fa0,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      uVar3 = uStackX_8;
      lVar7 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar7 + 0x170);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uVar3;
      cVar4 = func_0x000141d81700(uVar3 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar8 = func_0x000141f8b2c0(&uStack_28), lVar8 != 0)) {
        func_0x000141f6db10(lVar8,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar7 + 0x178);
      *(int *)(lVar7 + 0x178) = iVar2 + 1;
      if (*(int *)(lVar7 + 0x17c) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
      lVar8 = func_0x0001443f746c(&UNK_144bd5000,&UNK_14457b294);
      lVar7 = 0;
      while (lVar8 != 0) {
        lVar9 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
        lVar7 = lVar8;
        lVar8 = lVar9;
      }
      FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
      lVar6 = *(longlong *)(lVar6 + 0x270);
      plVar11 = (longlong *)(lVar6 + 0x180);
      FUN_141f88ac0(&uStack_28,0);
      uStack_20 = 0;
      FUN_141f88ac0(&uStack_28,param_1);
      uStack_20 = uStackX_8;
      cVar4 = func_0x000141d81700(uStackX_8 & 0xffffffff,0);
      if ((uStack_20._4_4_ != 0 || cVar4 == '\0') &&
         (lVar7 = func_0x000141f8b2c0(&uStack_28), lVar7 != 0)) {
        func_0x000141f6db10(lVar7,uStack_20);
      }
      FUN_1415283a0(plVar11);
      iVar2 = *(int *)(lVar6 + 0x188);
      *(int *)(lVar6 + 0x188) = iVar2 + 1;
      if (*(int *)(lVar6 + 0x18c) < iVar2 + 1) {
        FUN_140813630(plVar11,iVar2);
      }
      puVar1 = (undefined4 *)(*plVar11 + (longlong)iVar2 * 0x10);
      *puVar1 = uStack_28;
      puVar1[1] = uStack_24;
      puVar1[2] = (undefined4)uStack_20;
      puVar1[3] = uStack_20._4_4_;
    }
  }
  plVar11 = (longlong *)param_1[0x51];
  *(undefined2 *)((longlong)param_1 + 0x696) = 0;
  *(undefined1 *)(param_1 + 0xd3) = 0;
  if (plVar11 != (longlong *)0x0) {
    iVar2 = *(int *)((longlong)plVar11 + 0xc);
    if (iVar2 < iRam00000001461958d4) {
      uVar10 = iVar2 >> 0x1f & 0xffff;
      uVar5 = iVar2 + uVar10;
      lVar6 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
    }
    else {
      lVar6 = 0;
    }
    if (((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) && (param_1[0x52] != 0)) {
      iVar2 = *(int *)(param_1[0x52] + 0xc);
      if (iVar2 < iRam00000001461958d4) {
        uVar10 = iVar2 >> 0x1f & 0xffff;
        uVar5 = iVar2 + uVar10;
        lVar6 = (longlong)((int)uVar5 >> 0x10);
        lVar12 = *(longlong *)(lRam00000001461958c0 + lVar6 * 8) +
                 (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      if ((*(uint *)(lVar12 + 8) >> 0x1d & 1) == 0) {
        (**(code **)(*plVar11 + 0x280))(plVar11,CONCAT71((int7)((ulonglong)lVar6 >> 8),1));
        (**(code **)(*(longlong *)param_1[0x52] + 0x280))((longlong *)param_1[0x52],1);
      }
    }
  }
  (**(code **)(*(longlong *)param_1[0x4f] + 0x280))((longlong *)param_1[0x4f],1);
  (**(code **)(*(longlong *)param_1[0x4d] + 0x280))((longlong *)param_1[0x4d],1);
  (**(code **)(*(longlong *)param_1[0x53] + 0x280))((longlong *)param_1[0x53],1);
                    /* WARNING: Could not recover jumptable at 0x0001418850d0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)param_1[0x54] + 0x280))((longlong *)param_1[0x54],4);
  return;
}


