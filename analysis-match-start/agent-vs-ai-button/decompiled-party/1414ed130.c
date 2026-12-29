// Entry: 1414ed130
// Requested addresses: 1414ed130
// Status: ok

undefined8 FUN_1414ed130(longlong param_1,longlong param_2)

{
  int *piVar1;
  longlong lVar2;
  longlong *plVar3;
  uint uVar4;
  char cVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  longlong *plVar11;
  undefined8 *puVar12;
  undefined *puVar13;
  undefined *puVar14;
  longlong lVar15;
  undefined8 uVar16;
  int iVar17;
  longlong *plVar18;
  uint uVar19;
  undefined *puVar20;
  int iVar21;
  bool bVar22;
  undefined8 *puStackX_18;
  undefined *puStack_c8;
  undefined8 uStack_c0;
  undefined *puStack_b8;
  undefined8 uStack_b0;
  longlong lStack_a8;
  undefined8 uStack_a0;
  longlong lStack_98;
  undefined8 uStack_90;
  undefined8 *puStack_88;
  int iStack_80;
  undefined4 uStack_7c;
  longlong *plStack_78;
  longlong *plStack_70;
  undefined *puStack_68;
  int iStack_60;
  undefined8 *puStack_58;
  longlong *plStack_50;
  
  puVar20 = (undefined *)0x0;
  puStack_c8 = (undefined *)0x0;
  iVar17 = 0;
  uStack_c0 = 0;
  puVar12 = *(undefined8 **)(param_1 + 0x48);
  puVar10 = puVar12 + (longlong)*(int *)(param_1 + 0x50) * 0x10;
  if (puVar12 != puVar10) {
    do {
      puVar14 = puStack_c8;
      if (*(char *)((longlong)puVar12 + 0x4f) != '\0') {
        iVar6 = *(int *)(puVar12 + 1) + -1;
        if (*(int *)(puVar12 + 1) == 0) {
          iVar6 = 0;
        }
        uVar4 = uStack_c0._4_4_;
        if (iVar6 == 0) {
          uStack_c0 = (ulonglong)uStack_c0._4_4_ << 0x20;
          iVar17 = 0;
          if (uVar4 != 0) {
            FUN_140813ba0(&puStack_c8,0);
            puVar20 = puStack_c8;
            iVar17 = (int)uStack_c0;
          }
        }
        else {
          uVar16 = *puVar12;
          iVar7 = iVar17 + -1;
          if (iVar17 == 0) {
            iVar7 = 0;
          }
          uVar19 = iVar6 + 1;
          if (iVar7 < iVar6) {
            iVar17 = 0;
            uStack_c0 = (ulonglong)uStack_c0._4_4_ << 0x20;
            if (uVar4 != uVar19) {
              FUN_140813ba0(&puStack_c8,uVar19);
              iVar17 = (int)uStack_c0;
            }
            iVar17 = iVar17 + 1 + iVar6;
            uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar17);
            if ((int)uStack_c0._4_4_ < iVar17) {
              FUN_1408136b0(&puStack_c8);
              iVar17 = (int)uStack_c0;
            }
            puVar20 = puStack_c8;
            func_0x0001443f7454(puStack_c8,uVar16,(longlong)iVar6 * 2);
            *(undefined2 *)(puVar20 + (longlong)iVar6 * 2) = 0;
          }
          else {
            func_0x0001443f745a(puStack_c8,uVar16,(longlong)iVar6 * 2);
            *(undefined2 *)(puVar14 + (longlong)iVar6 * 2) = 0;
            iVar7 = iVar7 - iVar6;
            puVar20 = puVar14;
            if (iVar7 != 0) {
              iVar6 = (iVar17 - uVar19) - iVar7;
              if (iVar6 != 0) {
                func_0x0001443f745a(puVar14 + (longlong)(int)uVar19 * 2,
                                    puVar14 + (longlong)(int)(uVar19 + iVar7) * 2,
                                    (longlong)iVar6 * 2);
              }
              uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar17 - iVar7);
              FUN_1408137c0(&puStack_c8);
              puVar20 = puStack_c8;
              iVar17 = (int)uStack_c0;
            }
          }
        }
      }
      puVar12 = puVar12 + 0x10;
    } while (puVar12 != puVar10);
    if (1 < iVar17) {
      puStack_b8 = (undefined *)0x0;
      uStack_b0 = 0;
      FUN_140813ba0(&puStack_b8,0xb);
      iVar6 = (int)uStack_b0 + 0xb;
      uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar6);
      if (uStack_b0._4_4_ < iVar6) {
        FUN_1408136b0(&puStack_b8);
      }
      FUN_1408b88b0(puStack_b8,0xb,&UNK_144b7ef70,0xb,0x3f);
      plVar9 = (longlong *)FUN_141d9d020(*(undefined8 *)(param_2 + 0x28),&puStack_b8);
      puStack_88 = (undefined8 *)0x0;
      iVar6 = (int)plVar9[1];
      lVar15 = *plVar9;
      iStack_80 = iVar6;
      if (iVar6 == 0) {
        uStack_7c = 0;
      }
      else {
        FUN_140813260(&puStack_88,iVar6,0);
        puVar12 = puStack_88;
        do {
          *puVar12 = *(undefined8 *)((lVar15 - (longlong)puStack_88) + (longlong)puVar12);
          lVar2 = *(longlong *)((lVar15 - (longlong)puStack_88) + 8 + (longlong)puVar12);
          puVar12[1] = lVar2;
          if (lVar2 != 0) {
            *(int *)(lVar2 + 8) = *(int *)(lVar2 + 8) + 1;
          }
          puVar12 = puVar12 + 2;
          iVar6 = iVar6 + -1;
        } while (iVar6 != 0);
      }
      iVar6 = iStack_80;
      puStackX_18 = puStack_88;
      if (puStack_b8 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      puVar12 = puStackX_18 + (longlong)iVar6 * 2;
      if (puStackX_18 != puVar12) {
        do {
          iVar7 = 0;
          puStack_58 = (undefined8 *)*puStackX_18;
          plVar9 = (longlong *)puStackX_18[1];
          if (plVar9 != (longlong *)0x0) {
            *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
          }
          plStack_50 = plVar9;
          puVar10 = (undefined8 *)(**(code **)*puStack_58)();
          plStack_78 = (longlong *)*puVar10;
          plVar3 = (longlong *)puVar10[1];
          if (plVar3 != (longlong *)0x0) {
            *(int *)(plVar3 + 1) = (int)plVar3[1] + 1;
          }
          puStack_b8 = (undefined *)0x0;
          uStack_b0 = 0;
          plStack_70 = plVar3;
          FUN_140813ba0(&puStack_b8,0xc);
          iVar21 = (int)uStack_b0 + 0xc;
          uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar21);
          if (uStack_b0._4_4_ < iVar21) {
            FUN_1408136b0(&puStack_b8);
            iVar21 = (int)uStack_b0;
          }
          puVar14 = puStack_b8;
          FUN_1408b88b0(puStack_b8,0xc,&UNK_144b7ef80,0xc,0x3f);
          if ((int)plStack_78[1] != *(int *)((longlong)plStack_78 + 0x34)) {
            if (iVar21 == 0) {
              puVar14 = &DAT_1444f7a80;
            }
            else {
              iVar7 = iVar21 + -1;
            }
            iVar7 = FUN_140805110(iVar7,puVar14);
            plVar18 = plStack_78 + 7;
            if ((longlong *)plStack_78[8] != (longlong *)0x0) {
              plVar18 = (longlong *)plStack_78[8];
            }
            iVar7 = *(int *)((longlong)plVar18 +
                            ((longlong)(int)plStack_78[9] - 1U & (longlong)iVar7) * 4);
            if (iVar7 != -1) {
              lVar15 = *plStack_78;
              plVar18 = plStack_78;
              do {
                lVar2 = (longlong)iVar7 * 0x28;
                iVar8 = *(int *)((undefined8 *)(lVar15 + lVar2) + 1);
                if (iVar8 == iVar21) {
                  if (1 < iVar8) {
                    iVar8 = func_0x000141c73aa0(*(undefined8 *)(lVar15 + lVar2),puStack_b8);
                    bVar22 = iVar8 == 0;
                    plVar18 = plStack_78;
                    goto LAB_1414ed4fe;
                  }
LAB_1414ed74a:
                  if (iVar7 != -1) {
                    plVar11 = (longlong *)(*plVar18 + lVar2 + 0x10);
                    if (*plVar18 + lVar2 == 0) {
                      plVar11 = (longlong *)0x0;
                    }
                    if ((plVar11 != (longlong *)0x0) && (*plVar11 != 0)) {
                      bVar22 = true;
                      goto LAB_1414ed51b;
                    }
                  }
                  break;
                }
                bVar22 = iVar8 + iVar21 == 1;
LAB_1414ed4fe:
                if (bVar22) goto LAB_1414ed74a;
                lVar15 = *plVar18;
                iVar7 = *(int *)(lVar15 + 0x20 + lVar2);
              } while (iVar7 != -1);
            }
          }
          bVar22 = false;
LAB_1414ed51b:
          if (puStack_b8 != (undefined *)0x0) {
            FUN_141ca4720(puStack_b8);
          }
          if (bVar22) {
            lStack_a8 = 0;
            uStack_a0 = 0;
            FUN_140813ba0(&lStack_a8,0xc);
            iVar7 = (int)uStack_a0 + 0xc;
            uStack_a0 = CONCAT44(uStack_a0._4_4_,iVar7);
            if (uStack_a0._4_4_ < iVar7) {
              FUN_1408136b0(&lStack_a8);
            }
            FUN_1408b88b0(lStack_a8,0xc,&UNK_144b7ef80,0xc,0x3f);
            plVar18 = plStack_78;
            cVar5 = FUN_141d9d170(plStack_78,&lStack_a8);
            if (lStack_a8 != 0) {
              FUN_141ca4720();
            }
            if (cVar5 != '\0') {
              lStack_98 = 0;
              uStack_90 = 0;
              FUN_140813ba0(&lStack_98,8);
              iVar7 = (int)uStack_90 + 8;
              uStack_90 = CONCAT44(uStack_90._4_4_,iVar7);
              if (uStack_90._4_4_ < iVar7) {
                FUN_1408136b0(&lStack_98);
              }
              FUN_1408b88b0(lStack_98,8,&UNK_144b77d28,8,0x3f);
              FUN_141d9d380(plVar18,&puStack_68,&lStack_98);
              if (lStack_98 != 0) {
                FUN_141ca4720();
              }
              puVar14 = &DAT_1444f7a80;
              if (iStack_60 != 0) {
                puVar14 = puStack_68;
              }
              puVar13 = &DAT_1444f7a80;
              if (iVar17 != 0) {
                puVar13 = puVar20;
              }
              iVar7 = func_0x000141c73aa0(puVar13,puVar14);
              if (iVar7 == 0) {
                if (puStack_68 != (undefined *)0x0) {
                  FUN_141ca4720();
                }
                if (plVar3 != (longlong *)0x0) {
                  plVar18 = plVar3 + 1;
                  *(int *)plVar18 = (int)*plVar18 + -1;
                  if ((int)*plVar18 == 0) {
                    (**(code **)*plVar3)(plVar3);
                    piVar1 = (int *)((longlong)plVar3 + 0xc);
                    *piVar1 = *piVar1 + -1;
                    if (*piVar1 == 0) {
                      (**(code **)(*plVar3 + 8))(plVar3,1);
                    }
                  }
                }
                if (plVar9 != (longlong *)0x0) {
                  plVar3 = plVar9 + 1;
                  *(int *)plVar3 = (int)*plVar3 + -1;
                  if ((int)*plVar3 == 0) {
                    (**(code **)*plVar9)(plVar9);
                    piVar1 = (int *)((longlong)plVar9 + 0xc);
                    *piVar1 = *piVar1 + -1;
                    if (*piVar1 == 0) {
                      (**(code **)(*plVar9 + 8))(plVar9,1);
                    }
                  }
                }
                puVar12 = puStack_88;
                if (iVar6 != 0) {
                  plVar9 = puStack_88 + 1;
                  do {
                    plVar3 = (longlong *)*plVar9;
                    if (plVar3 != (longlong *)0x0) {
                      plVar18 = plVar3 + 1;
                      *(int *)plVar18 = (int)*plVar18 + -1;
                      if ((int)*plVar18 == 0) {
                        (**(code **)*plVar3)(plVar3);
                        piVar1 = (int *)((longlong)plVar3 + 0xc);
                        *piVar1 = *piVar1 + -1;
                        if (*piVar1 == 0) {
                          (**(code **)(*plVar3 + 8))(plVar3,1);
                        }
                      }
                    }
                    plVar9 = plVar9 + 2;
                    iVar6 = iVar6 + -1;
                  } while (iVar6 != 0);
                }
                if (puVar12 != (undefined8 *)0x0) {
                  FUN_141ca4720(puVar12);
                }
                uVar16 = 1;
                goto LAB_1414ed725;
              }
              if (puStack_68 != (undefined *)0x0) {
                FUN_141ca4720();
              }
            }
          }
          if (plVar3 != (longlong *)0x0) {
            plVar18 = plVar3 + 1;
            *(int *)plVar18 = (int)*plVar18 + -1;
            if ((int)*plVar18 == 0) {
              (**(code **)*plVar3)(plVar3);
              piVar1 = (int *)((longlong)plVar3 + 0xc);
              *piVar1 = *piVar1 + -1;
              if (*piVar1 == 0) {
                (**(code **)(*plVar3 + 8))(plVar3,1);
              }
            }
          }
          if (plVar9 != (longlong *)0x0) {
            plVar3 = plVar9 + 1;
            *(int *)plVar3 = (int)*plVar3 + -1;
            if ((int)*plVar3 == 0) {
              (**(code **)*plVar9)(plVar9);
              piVar1 = (int *)((longlong)plVar9 + 0xc);
              *piVar1 = *piVar1 + -1;
              if (*piVar1 == 0) {
                (**(code **)(*plVar9 + 8))(plVar9,1);
              }
            }
          }
          puStackX_18 = puStackX_18 + 2;
        } while (puStackX_18 != puVar12);
        puStackX_18 = puStack_88;
      }
      if (iVar6 != 0) {
        plVar9 = puStackX_18 + 1;
        do {
          plVar3 = (longlong *)*plVar9;
          if (plVar3 != (longlong *)0x0) {
            plVar18 = plVar3 + 1;
            *(int *)plVar18 = (int)*plVar18 + -1;
            if ((int)*plVar18 == 0) {
              (**(code **)*plVar3)(plVar3);
              piVar1 = (int *)((longlong)plVar3 + 0xc);
              *piVar1 = *piVar1 + -1;
              if (*piVar1 == 0) {
                (**(code **)(*plVar3 + 8))(plVar3,1);
              }
            }
          }
          plVar9 = plVar9 + 2;
          iVar6 = iVar6 + -1;
        } while (iVar6 != 0);
      }
      if (puStackX_18 != (undefined8 *)0x0) {
        FUN_141ca4720(puStackX_18);
      }
    }
  }
  uVar16 = 0;
LAB_1414ed725:
  if (puVar20 != (undefined *)0x0) {
    FUN_141ca4720(puVar20);
  }
  return uVar16;
}


