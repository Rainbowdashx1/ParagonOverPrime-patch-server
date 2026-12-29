// Entry: 141a1f056
// Requested addresses: 141a1f056
// Status: ok

int FUN_141a1f056(longlong param_1)

{
  longlong *plVar1;
  undefined8 *puVar2;
  char cVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  int iVar9;
  longlong *plVar10;
  longlong *plVar11;
  int iVar12;
  int iVar13;
  longlong lStackX_20;
  undefined8 in_stack_00000040;
  undefined8 uStack0000000000000058;
  undefined8 in_stack_00000060;
  undefined8 in_stack_00000068;
  
  FUN_141595520();
  lVar5 = FUN_1414e1050(param_1);
  FUN_140812d60(lVar5 + 0x2a0,param_1);
  lVar5 = FUN_1414e04a0(param_1);
  if (lVar5 != 0) {
    lVar6 = func_0x0001443f746c(&UNK_144be9e90,&UNK_14457b294);
    lVar4 = 0;
    while (lVar8 = lVar6, lVar8 != 0) {
      lVar6 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
      lVar4 = lVar8;
    }
    FUN_141d7e0a0(&uStack0000000000000058,lVar4 + 4,1);
    lVar8 = uStack0000000000000058;
    lVar4 = *(longlong *)(lVar5 + 0x38);
    iVar13 = *(int *)(lVar5 + 0x40);
    for (lVar6 = lVar4; lVar6 != (longlong)iVar13 * 0x10 + lVar4; lVar6 = lVar6 + 0x10) {
      if (((*(longlong *)(lVar6 + 8) == lVar8) && (param_1 != 0)) &&
         (lVar7 = FUN_141f8b650(lVar6), param_1 == lVar7)) {
        iVar13 = (int)(lVar6 - lVar4 >> 4);
        if (iVar13 != -1) {
          iVar12 = *(int *)(lVar5 + 0x40);
          iVar9 = (iVar12 - iVar13) + -1;
          if (0 < iVar9) {
            iVar9 = 1;
          }
          if (iVar9 != 0) {
            memcpy((longlong)iVar13 * 0x10 + *(longlong *)(lVar5 + 0x38),
                   (longlong)(iVar12 - iVar9) * 0x10 + *(longlong *)(lVar5 + 0x38),
                   (longlong)iVar9 << 4);
            iVar12 = *(int *)(lVar5 + 0x40);
          }
          *(int *)(lVar5 + 0x40) = iVar12 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(lVar5 + 0x38);
    lVar6 = func_0x0001443f746c(&UNK_144be9f10,&UNK_14457b294);
    lVar4 = 0;
    while (lVar6 != 0) {
      lVar8 = func_0x0001443f746c(lVar6 + 2,&UNK_14457b294);
      lVar4 = lVar6;
      lVar6 = lVar8;
    }
    FUN_141d7e0a0(&uStack0000000000000058,lVar4 + 4,1);
    lVar8 = uStack0000000000000058;
    lVar4 = *(longlong *)(lVar5 + 0x48);
    iVar13 = *(int *)(lVar5 + 0x50);
    for (lVar6 = lVar4; lVar6 != (longlong)iVar13 * 0x10 + lVar4; lVar6 = lVar6 + 0x10) {
      if (((*(longlong *)(lVar6 + 8) == lVar8) && (param_1 != 0)) &&
         (lVar7 = FUN_141f8b650(lVar6), param_1 == lVar7)) {
        iVar13 = (int)(lVar6 - lVar4 >> 4);
        if (iVar13 != -1) {
          iVar12 = *(int *)(lVar5 + 0x50);
          iVar9 = (iVar12 - iVar13) + -1;
          if (0 < iVar9) {
            iVar9 = 1;
          }
          if (iVar9 != 0) {
            memcpy((longlong)iVar13 * 0x10 + *(longlong *)(lVar5 + 0x48),
                   (longlong)(iVar12 - iVar9) * 0x10 + *(longlong *)(lVar5 + 0x48),
                   (longlong)iVar9 << 4);
            iVar12 = *(int *)(lVar5 + 0x50);
          }
          *(int *)(lVar5 + 0x50) = iVar12 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(lVar5 + 0x48);
  }
  lVar5 = func_0x0001414e1470(param_1);
  if (lVar5 != 0) {
    lVar6 = func_0x0001443f746c(&UNK_144be9f90,&UNK_14457b294);
    lVar4 = 0;
    while (lVar8 = lVar6, lVar8 != 0) {
      lVar6 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
      lVar4 = lVar8;
    }
    FUN_141d7e0a0(&uStack0000000000000058,lVar4 + 4,1);
    lVar8 = uStack0000000000000058;
    lVar4 = *(longlong *)(lVar5 + 0x78);
    iVar13 = *(int *)(lVar5 + 0x80);
    for (lVar6 = lVar4; lVar6 != (longlong)iVar13 * 0x10 + lVar4; lVar6 = lVar6 + 0x10) {
      if (((*(longlong *)(lVar6 + 8) == lVar8) && (param_1 != 0)) &&
         (lVar7 = FUN_141f8b650(lVar6), param_1 == lVar7)) {
        iVar13 = (int)(lVar6 - lVar4 >> 4);
        if (iVar13 != -1) {
          iVar12 = *(int *)(lVar5 + 0x80);
          iVar9 = (iVar12 - iVar13) + -1;
          if (0 < iVar9) {
            iVar9 = 1;
          }
          if (iVar9 != 0) {
            memcpy((longlong)iVar13 * 0x10 + *(longlong *)(lVar5 + 0x78),
                   (longlong)(iVar12 - iVar9) * 0x10 + *(longlong *)(lVar5 + 0x78),
                   (longlong)iVar9 << 4);
            iVar12 = *(int *)(lVar5 + 0x80);
          }
          *(int *)(lVar5 + 0x80) = iVar12 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(lVar5 + 0x78);
  }
  lVar5 = FUN_1414e1050(param_1);
  FUN_140812d60(lVar5 + 0x150,param_1);
  lVar5 = FUN_1414e1050(param_1);
  FUN_140812d60(lVar5 + 0x1c8,param_1);
  lVar5 = FUN_1414e1050(param_1);
  FUN_140812d60(lVar5 + 0x330,param_1);
  lVar5 = FUN_1414e1050(param_1);
  plVar10 = (longlong *)(lVar5 + 0x2d0);
  in_stack_00000068 = in_stack_00000040;
  iVar12 = 0;
  iVar13 = 0;
  if (*(int *)(lVar5 + 0x2e4) < 1) {
    iVar9 = *(int *)(lVar5 + 0x2d8);
    if (0 < iVar9) {
      lVar4 = 0;
      uStack0000000000000058 = lStackX_20;
      do {
        if ((((*(int *)(lVar4 + 8 + *plVar10) == 0) ||
             (plVar11 = *(longlong **)(lVar4 + *plVar10), plVar11 == (longlong *)0x0)) ||
            (cVar3 = (**(code **)(*plVar11 + 0x20))(plVar11,param_1), cVar3 != '\0')) ||
           (cVar3 = (**(code **)(*plVar11 + 0x28))(plVar11), cVar3 != '\0')) {
          FUN_140812ec0(plVar10,iVar12,1);
          iVar13 = iVar13 + 1;
        }
        else {
          iVar12 = iVar12 + 1;
          lVar4 = lVar4 + 0x10;
        }
        iVar9 = *(int *)(lVar5 + 0x2d8);
      } while (iVar12 < iVar9);
    }
    iVar12 = iVar9 * 2;
    if (iVar12 < 3) {
      iVar12 = 2;
    }
    *(int *)(lVar5 + 0x2e0) = iVar12;
    if (*(int *)(lVar5 + 0x2dc) != iVar9) {
      FUN_140813b30(plVar10,iVar9);
    }
  }
  else {
    plVar10 = (longlong *)*plVar10;
    plVar11 = plVar10 + (longlong)*(int *)(lVar5 + 0x2d8) * 2;
    if (plVar10 == plVar11) {
      iVar13 = 0;
    }
    else {
      do {
        if ((((int)plVar10[1] != 0) && (plVar1 = (longlong *)*plVar10, plVar1 != (longlong *)0x0))
           && (cVar3 = (**(code **)(*plVar1 + 0x20))(plVar1,param_1), cVar3 != '\0')) {
          if (((int)plVar10[1] != 0) &&
             (puVar2 = (undefined8 *)*plVar10, puVar2 != (undefined8 *)0x0)) {
            (**(code **)*puVar2)(puVar2,0);
            if (*plVar10 != 0) {
              lVar4 = FUN_141cb53c0(*plVar10,0,0);
              *plVar10 = lVar4;
            }
            *(undefined4 *)(plVar10 + 1) = 0;
          }
          iVar13 = iVar13 + 1;
        }
        plVar10 = plVar10 + 2;
      } while (plVar10 != plVar11);
      if (0 < iVar13) {
        *(undefined4 *)(lVar5 + 0x2e0) = 0;
      }
    }
  }
  return iVar13;
}


