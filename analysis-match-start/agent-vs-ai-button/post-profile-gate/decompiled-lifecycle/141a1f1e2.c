// Entry: 141a1f1e2
// Requested addresses: 141a1f1e2
// Status: ok

int FUN_141a1f1e2(void)

{
  undefined8 *puVar1;
  longlong lVar2;
  char cVar3;
  longlong lVar4;
  longlong lVar5;
  int iVar6;
  longlong *plVar7;
  longlong *plVar8;
  int iVar9;
  longlong unaff_RSI;
  int iVar10;
  longlong lVar11;
  int unaff_R12D;
  longlong unaff_R14;
  longlong unaff_R15;
  longlong lStackX_20;
  undefined8 in_stack_00000040;
  undefined8 uStack0000000000000058;
  undefined8 in_stack_00000060;
  undefined8 in_stack_00000068;
  
  lVar4 = func_0x0001443f746c(&UNK_144be9f90,&UNK_14457b294);
  while (lVar11 = lVar4, lVar11 != 0) {
    lVar4 = func_0x0001443f746c(lVar11 + 2,&UNK_14457b294);
    unaff_R15 = lVar11;
  }
  FUN_141d7e0a0(&uStack0000000000000058,unaff_R15 + 4,unaff_R12D);
  lVar2 = uStack0000000000000058;
  lVar4 = *(longlong *)(unaff_R14 + 0x78);
  iVar10 = *(int *)(unaff_R14 + 0x80);
  lVar11 = lVar4;
  do {
    if (lVar11 == (longlong)iVar10 * 0x10 + lVar4) {
code_r0x000140812d60:
      FUN_1415283a0(unaff_R14 + 0x78);
      lVar4 = FUN_1414e1050();
      FUN_140812d60(lVar4 + 0x150);
      lVar4 = FUN_1414e1050();
      FUN_140812d60(lVar4 + 0x1c8);
      lVar4 = FUN_1414e1050();
      FUN_140812d60(lVar4 + 0x330);
      lVar4 = FUN_1414e1050();
      plVar7 = (longlong *)(lVar4 + 0x2d0);
      in_stack_00000068 = in_stack_00000040;
      iVar9 = 0;
      iVar10 = 0;
      if (*(int *)(lVar4 + 0x2e4) < 1) {
        iVar6 = *(int *)(lVar4 + 0x2d8);
        if (0 < iVar6) {
          lVar11 = 0;
          uStack0000000000000058 = lStackX_20;
          do {
            if (((*(int *)(lVar11 + 8 + *plVar7) == 0) ||
                (plVar8 = *(longlong **)(lVar11 + *plVar7), plVar8 == (longlong *)0x0)) ||
               ((cVar3 = (**(code **)(*plVar8 + 0x20))(plVar8), cVar3 != '\0' ||
                (cVar3 = (**(code **)(*plVar8 + 0x28))(plVar8), cVar3 != '\0')))) {
              FUN_140812ec0(plVar7,iVar9,1);
              iVar10 = iVar10 + 1;
            }
            else {
              iVar9 = iVar9 + 1;
              lVar11 = lVar11 + 0x10;
            }
            iVar6 = *(int *)(lVar4 + 0x2d8);
          } while (iVar9 < iVar6);
        }
        iVar9 = iVar6 * 2;
        if (iVar9 < 3) {
          iVar9 = 2;
        }
        *(int *)(lVar4 + 0x2e0) = iVar9;
        if (*(int *)(lVar4 + 0x2dc) != iVar6) {
          FUN_140813b30(plVar7,iVar6);
        }
      }
      else {
        plVar7 = (longlong *)*plVar7;
        plVar8 = plVar7 + (longlong)*(int *)(lVar4 + 0x2d8) * 2;
        if (plVar7 == plVar8) {
          iVar10 = 0;
        }
        else {
          do {
            if ((((int)plVar7[1] != 0) && ((longlong *)*plVar7 != (longlong *)0x0)) &&
               (cVar3 = (**(code **)(*(longlong *)*plVar7 + 0x20))(), cVar3 != '\0')) {
              if (((int)plVar7[1] != 0) &&
                 (puVar1 = (undefined8 *)*plVar7, puVar1 != (undefined8 *)0x0)) {
                (**(code **)*puVar1)(puVar1,0);
                if (*plVar7 != 0) {
                  lVar11 = FUN_141cb53c0(*plVar7,0,0);
                  *plVar7 = lVar11;
                }
                *(undefined4 *)(plVar7 + 1) = 0;
              }
              iVar10 = iVar10 + 1;
            }
            plVar7 = plVar7 + 2;
          } while (plVar7 != plVar8);
          if (0 < iVar10) {
            *(undefined4 *)(lVar4 + 0x2e0) = 0;
          }
        }
      }
      return iVar10;
    }
    if (((*(longlong *)(lVar11 + 8) == lVar2) && (unaff_RSI != 0)) &&
       (lVar5 = FUN_141f8b650(lVar11), unaff_RSI == lVar5)) {
      iVar10 = (int)(lVar11 - lVar4 >> 4);
      if (iVar10 != -1) {
        iVar9 = *(int *)(unaff_R14 + 0x80);
        iVar6 = (iVar9 - iVar10) + -1;
        if (0 < iVar6) {
          iVar6 = unaff_R12D;
        }
        if (iVar6 != 0) {
          memcpy((longlong)iVar10 * 0x10 + *(longlong *)(unaff_R14 + 0x78),
                 (longlong)(iVar9 - iVar6) * 0x10 + *(longlong *)(unaff_R14 + 0x78),
                 (longlong)iVar6 << 4);
          iVar9 = *(int *)(unaff_R14 + 0x80);
        }
        *(int *)(unaff_R14 + 0x80) = iVar9 + -1;
      }
      goto code_r0x000140812d60;
    }
    lVar11 = lVar11 + 0x10;
  } while( true );
}


