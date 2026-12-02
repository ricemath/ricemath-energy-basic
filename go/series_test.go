package energybasic

import (
 "errors"
 "math"
 "os"
 "reflect"
 "regexp"
 "strings"
 "testing"
)

func seriesReplay[T Float](t *testing.T){
 for name,f:=range map[string]func([]T,T)(T,error){"hdd_hourly":HddHourly[T],"cdd_hourly":CddHourly[T]}{
  r:=replay(t,name,func(_ string,a []T,l [][]T)(T,error){return f(l[0],a[0])});t.Logf("%s: %+v",name,r)
  require(t,r.Rows==29&&r.ErrorRows==9&&r.XRows==0,"%+v",r)
 }
 r:=replay(t,"degree_day_sum",func(v string,a []T,l [][]T)(T,error){
  p:=strings.Split(v,"/");kind:=DegreeDayKindHeating;if p[0]=="cooling"{kind=DegreeDayKindCooling}
  method:=map[string]DailyMethod{"mean":DailyMethodMean,"met_office":DailyMethodMetOffice,"single_sine":DailyMethodSingleSine}[p[1]]
  days:=make([][2]T,len(l[0])/2);for i:=range days{days[i]=[2]T{l[0][2*i],l[0][2*i+1]}}
  return DegreeDaySum(days,a[0],kind,method)
 });t.Logf("degree_day_sum: %+v",r);require(t,r.Rows==61&&r.ErrorRows==7&&r.XRows==0,"%+v",r)
 replayBins[T](t)
}

func replayBins[T Float](t *testing.T){
 suffix:="";if is32[T](){suffix="_f32"}
 data,err:=os.ReadFile("../tests/data/bins"+suffix+".tsv");require(t,err==nil,"%v",err)
 r:=replayReport{};counts:=map[string]int{}
 for _,line:=range strings.Split(strings.TrimSpace(string(data)),"\n"){
  if strings.HasPrefix(line,"#"){continue}
  f:=strings.Split(line,"\t");require(t,len(f)==10,"columns: %s",line)
  a,temps,h:=comma[T](f[2]),comma[T](f[3]),comma[T](f[4]);before:=append([]T(nil),h...)
  kind:=DegreeDayKindHeating;if f[1]=="cooling"{kind=DegreeDayKindCooling}
  var y []T
  switch f[0]{
  case "temperature_bins":err=TemperatureBins(temps,a[0],a[1],h);y=h
  case "degree_days_from_bins":y,err=scalarResult(DegreeDaysFromBins(temps,h,a[0],kind))
  case "bin_energy":y,err=scalarResult(BinEnergy(temps,h,a[0],a[1],a[2]))
  default:t.Fatalf("unknown function %s",f[0])
  }
  r.Rows++;counts[f[0]]++
  if f[5]!="-"{
   r.ErrorRows++;var e *InvalidInputError
   require(t,f[5]=="NoValue"&&errors.Is(err,ErrNoValue)||errors.As(err,&e)&&f[5]=="InvalidInput:"+e.Name,"%s: %v",line,err)
   for i:=range h{require(t,math.Float64bits(float64(h[i]))==math.Float64bits(float64(before[i])),"mutated on error: %s",line)}
   continue
  }
  require(t,err==nil,"%s: %v",line,err)
  o,x:=comma[float64](f[6]),comma[float64](f[9]);scale:=num(f[7]);bound:=num(f[8])*float64(epsilon[T]())*scale
  require(t,len(y)==len(o)&&len(y)==len(x),"shape %s",line)
  for i,v:=range y{require(t,math.Abs(float64(v)-o[i])<=bound&&math.Abs(float64(v)-x[i])<=bound+1e-6*scale,"O/X %s: %v",line,y)}
  r.XRows++
 }
 require(t,r.Rows==149&&len(counts)==3,"%+v",r);for name,n:=range counts{require(t,n>=40,"%s rows %d",name,n)};t.Logf("bins: %+v",r)
}

func TestCddHourlyBinEnergyReplay64(t *testing.T){seriesReplay[float64](t)}
func TestCddHourlyBinEnergyReplay32(t *testing.T){seriesReplay[float32](t)}

func TestEveryRustFunctionHasAGoFunction(t *testing.T){
 ports:=map[string]any{
 "balance_point": BalancePoint[float64],
 "degree_day_energy": DegreeDayEnergy[float64],
 "ua_from_energy": UaFromEnergy[float64],
 "hdd_single_triangle": HddSingleTriangle[float64],
 "cdd_single_triangle": CddSingleTriangle[float64],
 "hdd_double_triangle": HddDoubleTriangle[float64],
 "cdd_double_triangle": CddDoubleTriangle[float64],
 "hdd_mean": HddMean[float64],
 "cdd_mean": CddMean[float64],
 "hdd_met_office": HddMetOffice[float64],
 "cdd_met_office": CddMetOffice[float64],
