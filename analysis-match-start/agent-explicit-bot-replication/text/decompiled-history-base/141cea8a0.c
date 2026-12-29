
void FUN_141cea8a0(undefined8 param_1,longlong *param_2)

{
  longlong *plVar1;
  undefined1 auStackX_10 [24];
  
  plVar1 = *(longlong **)(*param_2 + 8);
  if ((*(byte *)(plVar1 + 5) & 2) != 0) {
    auStackX_10[0] = 0;
    if (*(longlong *)plVar1[1] + 1U <= (ulonglong)((longlong *)plVar1[1])[1]) {
      *(longlong *)plVar1[1] = *(longlong *)plVar1[1] + 1;
      return;
    }
    (**(code **)(*plVar1 + 0x150))(plVar1,auStackX_10,1);
  }
  return;
}

