// Requested: 143a0f79c
// Entry: 143a0f710
// End: 143a0f8d7
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143a0f710(longlong *param_1,longlong param_2,longlong *param_3)

{
  undefined8 *puVar1;
  undefined4 *puVar2;
  char *pcVar3;
  char cVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  longlong *plVar9;
  int iVar10;
  undefined8 *puVar11;
  undefined *puVar12;
  undefined *puVar13;
  longlong lVar14;
  int iVar15;
  undefined *puStack_148;
  undefined8 uStack_140;
  undefined *puStack_138;
  int iStack_130;
  int iStack_12c;
  longlong alStack_128 [2];
  longlong alStack_118 [2];
  longlong alStack_108 [2];
  longlong lStack_f8;
  longlong lStack_e0;
  longlong lStack_d0;
  longlong *plStack_c0;
  int iStack_b8;
  longlong lStack_b0;
  longlong alStack_98 [2];
  longlong lStack_88;
  longlong lStack_70;
  longlong lStack_60;
  longlong *plStack_50;
  int iStack_48;
  longlong lStack_40;
  
  (**(code **)(*param_1 + 0x488))(param_1,param_3);
  plVar9 = (longlong *)param_1[0x187];
  plVar6 = plVar9 + (int)param_1[0x188];
  for (; plVar9 != plVar6; plVar9 = plVar9 + 1) {
    lVar5 = *plVar9;
    if (*(longlong *)(lVar5 + 0x280) == param_2) {
      FUN_143a4af40(lVar5 + 0xd0,&UNK_145459770,0,0x146131de8);
      FUN_143a4af40(lVar5 + 0xd0,&UNK_1453ec3c0,0,0x146131de8);
      plVar9 = (longlong *)param_1[0x187];
      plVar6 = plVar9 + (int)param_1[0x188];
      goto joined_r0x000143a0f7e1;
    }
  }
  if (param_3 != (longlong *)0x0) {
    if (param_2 == 0) {
      (**(code **)(*param_3 + 0x2c0))(param_3);
      (**(code **)(*param_3 + 0x2c8))(param_3);
      puVar11 = (undefined8 *)param_1[0x187];
      puVar1 = puVar11 + (int)param_1[0x188];
      for (; puVar11 != puVar1; puVar11 = puVar11 + 1) {
        pcVar3 = (char *)*puVar11;
        if (*pcVar3 == '\x01') {
          FUN_143a28ab0(alStack_108,0);
          FUN_143a43b00(alStack_108,&UNK_1453aedb0,0x146131de8);
          plVar6 = (longlong *)FUN_142755060();
          lVar5 = plVar6[0x23];
          if (lVar5 == 0) {
            (**(code **)(*plVar6 + 0x3a0))(plVar6);
            lVar5 = plVar6[0x23];
            if (lVar5 != 0) goto LAB_143a0f952;
          }
          else {
LAB_143a0f952:
            puVar7 = (undefined8 *)FUN_142754580(alStack_118);
            iVar10 = *(int *)(puVar7 + 1);
            if (iVar10 < 2) {
              iStack_130 = *(int *)(lVar5 + 0x30);
              lVar14 = (longlong)iStack_130;
              puVar13 = (undefined *)0x0;
              uVar8 = *(undefined8 *)(lVar5 + 0x28);
              puStack_138 = (undefined *)0x0;
              if (iStack_130 == 0) {
                iStack_12c = 0;
                iVar10 = iStack_130;
              }
              else {
                FUN_1408132f0(&puStack_138,iStack_130,0);
                puVar13 = puStack_138;
                func_0x0001443f7454(puStack_138,uVar8,lVar14 * 2);
                iVar10 = iStack_130;
              }
            }
            else {
              iVar15 = *(int *)(lVar5 + 0x30) + -1;
              puStack_148 = (undefined *)*puVar7;
              if (*(int *)(lVar5 + 0x30) == 0) {
                iVar15 = 0;
              }
              *puVar7 = 0;
              uStack_140._4_4_ = *(int *)((longlong)puVar7 + 0xc);
              puVar7[1] = 0;
              uStack_140._0_4_ = iVar10;
              if (uStack_140._4_4_ < iVar10 + iVar15) {
                FUN_140813ba0(&puStack_148);
              }
              FUN_141c42e00(&puStack_148,*(undefined8 *)(lVar5 + 0x28),iVar15);
              iVar10 = (int)uStack_140;
              puVar13 = puStack_148;
              iStack_12c = uStack_140._4_4_;
              uStack_140 = 0;
              puStack_148 = (undefined *)0x0;
            }
            puVar12 = &DAT_1444f7a80;
            if (iVar10 != 0) {
              puVar12 = puVar13;
            }
            uVar8 = FUN_143a26af0(alStack_98,alStack_108,puVar12,1);
            plVar9 = (longlong *)FUN_143a50b10(uVar8,alStack_128,0);
            plVar6 = (longlong *)(pcVar3 + 0xb8);
            if (plVar6 != plVar9) {
              if (*plVar6 != 0) {
                FUN_141ca4720();
              }
              *plVar6 = *plVar9;
              *plVar9 = 0;
              *(int *)(pcVar3 + 0xc0) = (int)plVar9[1];
              *(undefined4 *)(pcVar3 + 0xc4) = *(undefined4 *)((longlong)plVar9 + 0xc);
              plVar9[1] = 0;
            }
            if (alStack_128[0] != 0) {
              FUN_141ca4720();
            }
            plVar6 = plStack_50;
            iVar10 = iStack_48;
            if (lStack_40 != 0) {
              FUN_141ca4720();
              plVar6 = plStack_50;
              iVar10 = iStack_48;
            }
            for (; iVar10 != 0; iVar10 = iVar10 + -1) {
              if (*plVar6 != 0) {
                FUN_141ca4720();
              }
              plVar6 = plVar6 + 2;
            }
            if (plStack_50 != (longlong *)0x0) {
              FUN_141ca4720(plStack_50);
            }
            if (lStack_60 != 0) {
              FUN_141ca4720();
            }
            if (lStack_70 != 0) {
              FUN_141ca4720();
            }
            if (lStack_88 != 0) {
              FUN_141ca4720();
            }
            if (alStack_98[0] != 0) {
              FUN_141ca4720();
            }
            if (puVar13 != (undefined *)0x0) {
              FUN_141ca4720(puVar13);
            }
            if (alStack_118[0] != 0) {
              FUN_141ca4720();
            }
            pcVar3[200] = '\x01';
          }
          plVar6 = plStack_c0;
          iVar10 = iStack_b8;
          if (lStack_b0 != 0) {
            FUN_141ca4720();
            plVar6 = plStack_c0;
            iVar10 = iStack_b8;
          }
          for (; iVar10 != 0; iVar10 = iVar10 + -1) {
            if (*plVar6 != 0) {
              FUN_141ca4720();
            }
            plVar6 = plVar6 + 2;
          }
          if (plStack_c0 != (longlong *)0x0) {
            FUN_141ca4720(plStack_c0);
          }
          if (lStack_d0 != 0) {
            FUN_141ca4720();
          }
          if (lStack_e0 != 0) {
            FUN_141ca4720();
          }
          if (lStack_f8 != 0) {
            FUN_141ca4720();
          }
          if (alStack_108[0] != 0) {
            FUN_141ca4720();
          }
        }
      }
    }
    else {
      FUN_143a08d70(param_1,param_2,param_3[0x32]);
    }
  }
  return;
joined_r0x000143a0f7e1:
  if (plVar9 == plVar6) {
    lVar5 = FUN_143a075e0(_DAT_1462cb020,0);
LAB_143a0f809:
    puVar1 = (undefined8 *)(lVar5 + 0xb8);
    if ((undefined *)*puVar1 != &DAT_145459780) {
      iVar10 = *(int *)(lVar5 + 0xc4);
      iVar15 = 0;
      *(undefined4 *)(lVar5 + 0xc0) = 0;
      if (iVar10 != 8) {
        FUN_140813ba0(puVar1,8);
        iVar10 = *(int *)(lVar5 + 0xc4);
        iVar15 = *(int *)(lVar5 + 0xc0);
      }
      *(int *)(lVar5 + 0xc0) = iVar15 + 8;
      if (iVar10 < iVar15 + 8) {
        FUN_1408136b0(puVar1,iVar15);
      }
      puVar2 = (undefined4 *)*puVar1;
      *puVar2 = 0x63003f;
      puVar2[1] = 0x6f006c;
      puVar2[2] = 0x650073;
      puVar2[3] = 100;
    }
    *(undefined1 *)(lVar5 + 200) = 0;
    cVar4 = FUN_143a3f330(lVar5 + 0xd0,&UNK_145459770);
    if (cVar4 == '\0') {
      return;
    }
    FUN_143a4af40(lVar5 + 0xd0,&UNK_145459770,0,0x146131de8);
    return;
  }
  lVar5 = *plVar9;
  if (*(longlong *)(lVar5 + 0x280) == param_2) goto LAB_143a0f809;
  plVar9 = plVar9 + 1;
  goto joined_r0x000143a0f7e1;
}

