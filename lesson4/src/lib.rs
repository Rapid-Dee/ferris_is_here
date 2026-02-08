pub mod vectors {
    use std::collections::HashMap;

    pub fn avr(v:&Vec<i32>) -> f32 {
        let mut sum:f32 = 0.0;
        for i in v {
            sum += *i as f32;
        }
        sum/(v.len() as f32)
    }

    pub fn copy(v:&Vec<i32>) -> Vec<i32> {
        let mut v2  = Vec::new();
        for i in v { v2.push(*i);}
        v2
    }
    
    pub fn sort(v:&mut [i32]){
        //пузырьком :3 или я не помню)
        for _ in 0..v.len()-1 {
            for i in 0..v.len() {
                for j in 0..v.len() {
                    if v[i]<v[j] {
                        (v[i],v[j])=(v[j],v[i]);
                    }
                }
            }
        }
    }

    pub fn median(v:&Vec<i32>) -> i32 {
        let mut v2 = copy(v);
        sort(&mut v2);
        let index:usize = v2.len()/2;
        v2[index]
    }

    pub fn moda(v:&Vec<i32>) -> i32 {
        let mut map = HashMap::new();
        let mut max = 0;
        let mut key = v[0];
        for i in v {
            let count = map.entry(i).or_insert(0);
            *count += 1;
            if *count > max { key = *i; max = *count; }
        }
        key
    }
}
pub mod pig_latin {
    pub fn translate(s:&str) -> String{

        let s = String::from(s);
        let s = s.split(" ");
        let mut v:Vec<String> = Vec::new();
        for i in s {
            v.push((*i).to_string());
        }
        let mut result = String::new();
        for mut word in v {
            let s2:String = word.to_lowercase().chars().nth(0).unwrap().to_string();
            let s1:String = word.to_lowercase()[1..].chars().collect();
            match "aiueoy".find(&s2) {
            None => word = format!("{}-{}ay",s1,s2),
            Some(_) => word = format!("{}{}-hay",s2,s1),
            }
            if result.is_empty() {
                result =  format!("{word}");
            } else {
                result =  format!("{result} {word}");
            }
        }
        result
    }
}